//! As imagens já convertidas para o Slint: miniaturas (faixa e navegador) e imagens de tela
//! (lâmina grande). Na memória ficam só as imagens de tela da lâmina atual e das vizinhas (spec
//! JP, regra 6), lidas por um trabalhador; a lâmina aparece com as miniaturas e cada foto nítida
//! entra quando chega (spec MV, regra 1). Quem decide o que pedir é o `ScreenPlan` do editor.
//! As miniaturas também vêm de um trabalhador, pedidas por lista, e só um número limitado das
//! que nenhuma lista pede fica na memória (spec TR, regras 6 a 8; `ThumbPlan` do editor).

use std::collections::{HashMap, HashSet};

use lamina_core::{FrameContent, PhotoId, Project};
use lamina_editor::{Arrival, Cache, ScreenPlan, ThumbList, ThumbPlan};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

use crate::loader::Loader;
use crate::mailbox::Mailbox;
use crate::state::App;
use crate::thumb_loader::{ThumbLoader, ThumbPixels};

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;

/// Quantas fotos da seleção o painel de layouts pode mostrar numa prévia (uma lâmina cheia).
const PANEL_PHOTOS: usize = 24;

pub struct Images {
    /// Sobe a cada álbum novo: fotos de um álbum anterior que chegarem são ignoradas.
    epoch: u64,
    /// Sobe a cada álbum novo e a cada troca do lado das miniaturas: as que chegarem lidas no
    /// lado antigo são ignoradas (spec PF, seção 13).
    thumb_epoch: u64,
    /// O lado das miniaturas lidas agora (0 = o do disco).
    thumb_side: u32,
    plan: ScreenPlan,
    loader: Loader,
    screens: HashMap<PhotoId, Image>,
    /// Chegaram durante um deslize e entram quando ele termina (MV-B26).
    held: HashMap<PhotoId, Image>,
    thumbs: HashMap<PhotoId, Image>,
    thumb_plan: ThumbPlan,
    thumb_loader: ThumbLoader,
    /// Miniaturas que chegaram desde a última atualização das listas.
    fresh: Vec<PhotoId>,
    /// A foto original do quadro em modo recorte (spec RC, regra 9).
    original: Option<(PhotoId, Image)>,
    /// Chegou foto nítida nova desde o último desenho da lâmina.
    pub(crate) arrived: bool,
    /// Contadores somente para a primeira solicitação do álbum no modo P0 opt-in.
    memory_thumb_total: Option<usize>,
    memory_thumb_ids: Option<HashSet<PhotoId>>,
    memory_prepare_finished: bool,
    /// Adia o recheck até todas as leituras iniciadas antes do preparo responderem.
    thumb_recheck_after_pending: bool,
    memory_thumb_emitted: u8,
    memory_thumb_settled: bool,
    /// A lâmina está deslizando: as fotos nítidas que chegam esperam o fim (MV-B26).
    pub(crate) reveal: lamina_editor::photo_reveal::Reveal,
    /// Com o rolo (spec RL, regra 9): as fotos nítidas da lâmina viva entram uma por quadro depois
    /// de ir para ela; até lá, a miniatura (e a imagem pronta da lâmina por baixo).
    /// As imagens das fotos à vista (prévia e ampliada, spec VF), lidas fora da linha da janela;
    /// pedidas fora do plano das lâminas, com prioridade sobre as miniaturas da grade.
    viewed: HashMap<PhotoId, Image>,
    view_asked: std::collections::HashSet<PhotoId>,
}

impl Images {
    pub fn new(cache: &Cache, mailbox: &Mailbox) -> Self {
        Images {
            epoch: 0,
            thumb_epoch: 0,
            thumb_side: 0,
            plan: ScreenPlan::default(),
            loader: Loader::new(cache, mailbox),
            screens: HashMap::new(),
            held: HashMap::new(),
            thumbs: HashMap::new(),
            thumb_plan: ThumbPlan::default(),
            thumb_loader: ThumbLoader::new(cache, mailbox),
            fresh: Vec::new(),
            original: None,
            arrived: false,
            memory_thumb_total: None,
            memory_thumb_ids: None,
            memory_prepare_finished: false,
            thumb_recheck_after_pending: false,
            memory_thumb_emitted: 0,
            memory_thumb_settled: false,
            reveal: Default::default(),
            viewed: HashMap::new(),
            view_asked: std::collections::HashSet::new(),
        }
    }

    /// Um `Images` sem os trabalhadores (testes do gate da lâmina: nenhuma leitura sai).
    #[cfg(test)]
    pub fn new_for_test() -> Self {
        Images {
            epoch: 0,
            thumb_epoch: 0,
            thumb_side: 0,
            plan: ScreenPlan::default(),
            loader: Loader::new_for_test(),
            screens: HashMap::new(),
            held: HashMap::new(),
            thumbs: HashMap::new(),
            thumb_plan: ThumbPlan::default(),
            thumb_loader: ThumbLoader::new_for_test(),
            fresh: Vec::new(),
            original: None,
            arrived: false,
            memory_thumb_total: None,
            memory_thumb_ids: None,
            memory_prepare_finished: false,
            thumb_recheck_after_pending: false,
            memory_thumb_emitted: 0,
            memory_thumb_settled: false,
            reveal: Default::default(),
            viewed: HashMap::new(),
            view_asked: std::collections::HashSet::new(),
        }
    }

    /// Esquece tudo (álbum novo).
    pub fn clear(&mut self) {
        self.epoch += 1;
        self.thumb_epoch += 1;
        self.plan = ScreenPlan::default();
        self.memory_thumb_total = None;
        self.memory_thumb_ids = None;
        self.memory_prepare_finished = false;
        self.thumb_recheck_after_pending = false;
        self.memory_thumb_emitted = 0;
        self.memory_thumb_settled = false;
        self.screens.clear();
        self.held.clear();
        self.thumbs.clear();
        self.thumb_plan.forget();
        self.fresh.clear();
        self.original = None;
        self.viewed.clear();
        self.view_asked.clear();
    }

    /// Lê as miniaturas com `side` px no lado maior (o tamanho da peça da grade; spec PF, seção
    /// 13). Trocou: as da memória saem e as listas pedem de novo (`true`).
    pub fn set_thumb_side(&mut self, side: u32) -> bool {
        if side == self.thumb_side {
            return false;
        }
        self.thumb_side = side;
        self.thumb_epoch += 1;
        self.thumb_loader.set_side(side);
        self.thumbs.clear();
        self.thumb_plan.forget();
        self.fresh.clear();
        true
    }

    /// O cache ganhou imagens: as fotos que não tinham imagem de tela ou miniatura podem ser
    /// pedidas de novo.
    pub fn recheck(&mut self, project: &Project) {
        self.plan.recheck();
        if self.thumb_plan.pending() > 0 {
            self.thumb_recheck_after_pending = true;
            if self.memory_thumb_total.is_some() {
                self.memory_prepare_finished = false;
            }
            return;
        }
        self.retry_missing_thumbs(project);
    }

    fn retry_missing_thumbs(&mut self, project: &Project) {
        self.thumb_recheck_after_pending = false;
        if self.memory_thumb_total.is_some() {
            self.memory_prepare_finished = true;
        }
        let again = self.thumb_plan.recheck();
        self.ask_thumbs(project, &again);
        self.update_memory_thumb_progress();
    }

    /// A miniatura da foto, se já chegou (a lista pede antes, por [`Images::thumbs_for`]).
    pub fn thumb(&self, id: PhotoId) -> Option<Image> {
        self.thumbs.get(&id).cloned()
    }

    /// A lista `list` mostra agora as fotos `ids`: as que faltam vão para o trabalhador e as que
    /// passaram do limite saem (spec TR, regras 6 e 7). Devolve as que já chegaram.
    pub fn thumbs_for(
        &mut self,
        list: ThumbList,
        project: &Project,
        ids: &[PhotoId],
    ) -> HashMap<PhotoId, Image> {
        let orders = self.thumb_plan.want(list, ids);
        for id in &orders.drop {
            self.thumbs.remove(id);
        }
        // Pedidas que ninguém mais mostra saem da fila (rolar rápido; spec PF, regra 14).
        self.thumb_loader.cancel(&orders.cancel);
        self.ask_thumbs(project, &orders.load);
        ids.iter()
            .filter_map(|id| Some((*id, self.thumbs.get(id)?.clone())))
            .collect()
    }

    /// As miniaturas das fotos das lâminas e da capa (faixa, linha do tempo e lâmina) e de `extra`
    /// (a seleção, para as prévias do painel de layouts; até uma lâmina cheia). O painel de fotos
    /// pede as dele à parte, só perto da tela (spec PF, regra 14).
    pub fn album_thumbs(
        &mut self,
        project: &Project,
        extra: &[PhotoId],
    ) -> HashMap<PhotoId, Image> {
        let mut ids: Vec<PhotoId> = project
            .all_content()
            .flat_map(|s| &s.frames)
            .filter_map(|f| match &f.content {
                FrameContent::Photo { photo, .. } => Some(*photo),
                _ => None,
            })
            .collect();
        ids.extend(extra.iter().take(PANEL_PHOTOS));
        ids.sort_unstable();
        ids.dedup();
        if crate::opened::memory_metrics_enabled() && self.memory_thumb_total.is_none() {
            let loaded = ids.iter().filter(|id| self.thumbs.contains_key(id)).count();
            self.memory_thumb_total = Some(ids.len());
            self.memory_thumb_ids = Some(ids.iter().copied().collect());
            crate::opened::memory_mark(
                "album_thumbs_requested",
                &format!(
                    "requested={} loaded={loaded} pending={}",
                    ids.len(),
                    ids.len().saturating_sub(loaded)
                ),
            );
            if ids.is_empty() {
                self.memory_thumb_settled = true;
                self.emit_memory_thumb_progress(0, 0, 0);
                crate::opened::memory_mark(
                    "album_thumbs_settled",
                    "requested=0 loaded=0 pending=0 missing=0",
                );
            }
        }
        let images = self.thumbs_for(ThumbList::Album, project, &ids);
        if self.memory_thumb_total.is_some() {
            self.update_memory_thumb_progress();
        }
        images
    }

    fn ask_thumbs(&self, project: &Project, ids: &[PhotoId]) {
        let items = ids
            .iter()
            .filter_map(|id| Some((*id, project.photo(*id).ok()?.clone())))
            .collect();
        self.thumb_loader.ask(self.thumb_epoch, items);
    }

    /// Uma miniatura chegou do trabalhador (`None`: não há no cache).
    pub fn thumb_arrived(
        &mut self,
        epoch: u64,
        id: PhotoId,
        pixels: Option<ThumbPixels>,
        project: &Project,
    ) {
        if epoch != self.thumb_epoch {
            return;
        }
        let (keep, drop) = self.thumb_plan.arrived(id, pixels.is_some());
        for gone in &drop {
            self.thumbs.remove(gone);
        }
        if let (true, Some(pixels)) = (keep, pixels) {
            self.thumbs.insert(id, Image::from_rgb8(pixels));
            self.fresh.push(id);
        }
        if self.thumb_recheck_after_pending && self.thumb_plan.pending() == 0 {
            self.retry_missing_thumbs(project);
        }
        self.update_memory_thumb_progress();
    }

    fn update_memory_thumb_progress(&mut self) {
        let Some(total) = self.memory_thumb_total else {
            return;
        };
        if self.memory_thumb_settled {
            return;
        }
        let pending = self.thumb_plan.pending().min(total);
        let loaded = self.memory_thumb_ids.as_ref().map_or(0, |ids| {
            ids.iter().filter(|id| self.thumbs.contains_key(id)).count()
        });
        let (resolved, settled) =
            memory_progress_counts(total, pending, loaded, self.memory_prepare_finished);
        let missing = resolved.saturating_sub(loaded);
        self.emit_memory_thumb_progress(total, resolved, loaded);
        if settled {
            self.memory_thumb_settled = true;
            crate::opened::memory_mark(
                "album_thumbs_settled",
                &format!("requested={total} loaded={loaded} pending=0 missing={missing}"),
            );
        }
    }

    fn emit_memory_thumb_progress(&mut self, total: usize, resolved: usize, loaded: usize) {
        let pending = total.saturating_sub(resolved);
        let missing = resolved.saturating_sub(loaded);
        let (emitted, steps) =
            crate::opened::memory_progress_steps(total, resolved, self.memory_thumb_emitted);
        self.memory_thumb_emitted = emitted;
        for percent in steps {
            crate::opened::memory_mark(
                "album_thumbs_progress",
                &format!(
                    "percent={percent} requested={total} loaded={loaded} pending={pending} missing={missing}"
                ),
            );
        }
    }

    /// Todas as miniaturas que já chegaram.
    pub fn thumbs_map(&self) -> &HashMap<PhotoId, Image> {
        &self.thumbs
    }

    /// As miniaturas que chegaram desde a última vez.
    pub fn take_fresh(&mut self) -> Vec<PhotoId> {
        std::mem::take(&mut self.fresh)
    }

    /// As fotos de tela já foram todas lidas (a filmagem espera por isto).
    #[cfg(any(test, feature = "filmagem"))]
    pub fn screens_idle(&self) -> bool {
        self.loader.idle()
    }

    /// Quantas miniaturas foram pedidas e ainda não chegaram.
    pub fn thumbs_pending(&self) -> usize {
        self.thumb_plan.pending()
    }

    /// As imagens das fotos da lâmina `index`: a de tela, ou a miniatura enquanto ela não chega.
    /// Pede ao trabalhador as que faltam (a lâmina atual primeiro) e solta as que saíram.
    pub fn spread(&mut self, project: &Project, index: usize) -> HashMap<PhotoId, Image> {
        let asked = self.plan.go(project, index);
        for id in &asked.release {
            self.screens.remove(id);
            self.held.remove(id);
        }
        if !asked.photos.is_empty() {
            let items = asked
                .photos
                .iter()
                .filter_map(|id| Some((*id, project.photo(*id).ok()?.clone())))
                .collect();
            self.loader.ask(self.epoch, index, items);
        }
        // A lâmina parada mostra na hora as fotos nítidas que já estão na memória: sem isto, criar
        // uma lâmina com fotos já lidas deixava o gate fechado para sempre (a navegação esvazia o
        // `revealed` e nada chega para reabri-lo — bug da beta 10.2). Deslizando, o gate continua e
        // as fotos entram uma por quadro (`reveal_next`).
        if !self.reveal.is_sliding() {
            let ids = photos_of(project, index);
            self.reveal_arrived(&ids);
        }
        let mut images = HashMap::new();
        for id in photos_of(project, index) {
            let original = self
                .original
                .as_ref()
                .filter(|(o, _)| *o == id)
                .map(|(_, img)| img.clone());
            let img = original
                .or_else(|| self.sharp(id).cloned())
                .or_else(|| self.thumb(id));
            if let Some(img) = img {
                images.insert(id, img);
            }
        }
        images
    }

    /// Uma foto de tela chegou do trabalhador (`None`: não há imagem de tela no cache). A foto
    /// à vista (spec VF) é aceita fora do plano — e a imagem serve às duas coisas: a lâmina e a
    /// vista (antes, o pedido da vista desviava a imagem e a lâmina ficava na miniatura para
    /// sempre — bug da beta 10.2).
    pub fn screen_arrived(&mut self, epoch: u64, id: PhotoId, pixels: Option<Pixels>) {
        if epoch != self.epoch {
            return;
        }
        let viewing = self.view_asked.contains(&id);
        let Some(pixels) = pixels else {
            if viewing {
                self.view_asked.remove(&id);
            } else {
                self.plan.failed(id);
            }
            return;
        };
        if viewing {
            let copy = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                pixels.as_bytes(),
                pixels.width(),
                pixels.height(),
            );
            self.view_arrived(epoch, id, Some(copy));
        }
        // A imagem é da lâmina também: sem isto, a foto que passou pela vista nunca saía da
        // miniatura na lâmina atual.
        match self.plan.arrived(id, self.reveal.is_sliding()) {
            Arrival::Show => {
                self.screens.insert(id, Image::from_rgba8(pixels));
                self.arrived = true;
            }
            Arrival::Hold => {
                self.held.insert(id, Image::from_rgba8(pixels));
            }
            Arrival::Discard => {
                // Foto pedida só pela vista e que agora está na lâmina: entra, e o gate abre
                // (não veio do plano, então ninguém a revelaria num quadro desenhado).
                if viewing {
                    self.screens.insert(id, Image::from_rgba8(pixels));
                    self.reveal.mark(id);
                    self.arrived = true;
                }
            }
        }
    }

    /// A imagem da foto à vista (prévia e ampliada, spec VF): a lida para a vista, ou a de tela,
    /// ou a miniatura enquanto não chega. Pede a leitura se falta, mas só se a foto ainda não está
    /// na fila da lâmina (evita trabalho duplicado).
    pub fn photo_view(&mut self, project: &Project, id: PhotoId) -> Option<Image> {
        if !self.view_asked.contains(&id)
            && !self.viewed.contains_key(&id)
            && !self.screens.contains_key(&id)
            && let Ok(photo) = project.photo(id)
        {
            self.view_asked.insert(id);
            self.loader.ask_view(self.epoch, vec![(id, photo.clone())]);
        }
        self.viewed
            .get(&id)
            .cloned()
            .or_else(|| self.sharp(id).cloned())
            .or_else(|| self.thumb(id))
    }

    /// A imagem de foto à vista chegou (fora do plano das lâminas, spec VF).
    pub fn view_arrived(&mut self, epoch: u64, id: PhotoId, pixels: Option<Pixels>) {
        if epoch != self.epoch || !self.view_asked.contains(&id) {
            return;
        }
        if let Some(pixels) = pixels {
            self.viewed.insert(id, Image::from_rgba8(pixels));
        } else {
            self.view_asked.remove(&id);
        }
    }

    /// A versão da imagem que a lâmina grande mostra para a foto (spec MV, regra 2): muda quando
    /// a foto muda e quando a miniatura dá lugar à foto nítida (ou à original do recorte).
    pub fn version(&self, id: PhotoId) -> i32 {
        let kind = if self.original_id() == Some(id) {
            2
        } else if self.sharp(id).is_some() {
            1
        } else {
            0
        };
        i32::try_from(id.get() * 4 + kind).unwrap_or(-1)
    }

    /// O número do álbum mostrado (sobe a cada álbum novo).
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// A foto nítida que a lâmina grande pode mostrar agora.
    fn sharp(&self, id: PhotoId) -> Option<&Image> {
        self.screens.get(&id).filter(|_| self.reveal.shows(id))
    }

    /// Outra lâmina viva (rolo): as fotos nítidas voltam a entrar uma por quadro.
    pub fn reset_reveal(&mut self) {
        self.reveal.reset();
    }

    /// A próxima foto nítida de `ids` (a lâmina viva) que já chegou entra: a foto e a imagem dela.
    pub fn reveal_next(&mut self, ids: &[PhotoId]) -> Option<(PhotoId, Image)> {
        let arrived = |id: PhotoId| self.screens.contains_key(&id);
        let id = self.reveal.next(ids, &arrived)?;
        Some((id, self.screens.get(&id)?.clone()))
    }

    /// Revela de uma vez as fotos nítidas de `ids` que já chegaram: com a janela parada nenhum
    /// quadro novo desenhava, e a lâmina ficava na miniatura para sempre (revela todas, sem o
    /// passo de uma por quadro).
    pub fn reveal_arrived(&mut self, ids: &[PhotoId]) {
        let arrived = |id: PhotoId| self.screens.contains_key(&id);
        self.reveal.arrived(ids, &arrived);
    }

    /// A lâmina começou a deslizar (navegação).
    pub fn start_slide(&mut self) {
        self.reveal.start_slide();
    }

    /// O deslize terminou: as fotos nítidas guardadas entram agora. `true` se alguma entrou.
    pub fn slide_ended(&mut self) -> bool {
        self.reveal.end_slide();
        let ids = self.plan.slide_ended();
        for id in &ids {
            if let Some(img) = self.held.remove(id) {
                self.screens.insert(*id, img);
            }
        }
        !ids.is_empty()
    }

    pub fn original_id(&self) -> Option<PhotoId> {
        self.original.as_ref().map(|(id, _)| *id)
    }

    /// A foto original do recorte, já convertida pelo trabalhador.
    pub fn set_original(&mut self, id: PhotoId, pixels: Pixels) {
        self.original = Some((id, Image::from_rgba8(pixels)));
    }

    pub fn clear_original(&mut self) {
        self.original = None;
    }
}

fn memory_progress_counts(
    total: usize,
    pending: usize,
    loaded: usize,
    prepare_finished: bool,
) -> (usize, bool) {
    let loaded = loaded.min(total);
    let resolved = if prepare_finished {
        total.saturating_sub(pending.min(total))
    } else {
        loaded
    };
    let settled = pending == 0 && (prepare_finished || loaded == total);
    (resolved, settled)
}

/// Depois de tratar as mensagens: as linhas das miniaturas que chegaram são trocadas e, se chegou
/// foto nítida, a lâmina é redesenhada uma vez só — já com as fotos da lâmina atual reveladas
/// (sem esperar um quadro novo, que com a janela parada não vinha).
pub fn after_arrivals(app: &mut App) {
    let fresh = app.images.take_fresh();
    if !fresh.is_empty() {
        crate::thumbs::show(app, &fresh);
    }
    if app.images.arrived {
        let ids = app.session().map_or_else(Vec::new, |s| {
            lamina_editor::edits::spread_photos(s.project(), s.current())
        });
        app.images.reveal_arrived(&ids);
        std::mem::take(&mut app.images.arrived);
        crate::crop::refresh_spread(app);
    }
}

/// Fotos dos quadros da lâmina `index`.
fn photos_of(project: &Project, index: usize) -> Vec<PhotoId> {
    project.spreads.get(index).map_or_else(Vec::new, |s| {
        s.frames
            .iter()
            .filter_map(|f| match &f.content {
                FrameContent::Photo { photo, .. } => Some(*photo),
                _ => None,
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lamina_core::{Crop, RelRect};

    #[test]
    fn mm_b3_miniaturas_ausentes_aguardam_o_fim_do_preparo() {
        assert_eq!(memory_progress_counts(1000, 0, 0, false), (0, false));
        assert_eq!(memory_progress_counts(1000, 1000, 0, true), (0, false));
        assert_eq!(memory_progress_counts(1000, 0, 1000, false), (1000, true));
        assert_eq!(memory_progress_counts(1000, 0, 0, true), (1000, true));
    }

    fn foto() -> (PhotoId, Image) {
        let spec = lamina_core::AlbumSpec::new(
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Dpi::new(300).unwrap(),
        )
        .unwrap();
        let mut project = lamina_core::Project::new("teste", spec);
        let id = project.add_photo("foto.jpg", 10, 10);
        let pixels = SharedPixelBuffer::<Rgba8Pixel>::new(1, 1);
        (id, Image::from_rgba8(pixels))
    }

    #[test]
    fn lv_b21_reconfere_miniaturas_depois_da_leva_inicial_sem_loop() {
        let cm = lamina_core::Mm::from_cm(30.0);
        let spec =
            lamina_core::AlbumSpec::new(cm, cm, lamina_core::Dpi::new(300).unwrap()).unwrap();
        let mut project = lamina_core::Project::new("cache frio", spec);
        let ids: Vec<_> = (0..2)
            .map(|i| project.add_photo(format!("{i}.jpg"), 10, 10))
            .collect();
        let mut images = Images::new_for_test();
        assert_eq!(images.thumb_plan.want(ThumbList::Album, &ids).load, ids);

        // O preparo termina enquanto as duas leituras iniciais ainda estão na fila.
        images.recheck(&project);
        assert!(images.thumb_recheck_after_pending);
        images.thumb_arrived(0, ids[0], None, &project);
        assert_eq!(images.thumbs_pending(), 1);
        images.thumb_arrived(0, ids[1], None, &project);
        assert!(!images.thumb_recheck_after_pending);
        assert_eq!(images.thumbs_pending(), 2, "uma única segunda tentativa");

        for &id in &ids {
            images.thumb_arrived(0, id, None, &project);
        }
        assert_eq!(
            images.thumbs_pending(),
            0,
            "foto ilegível não entra em loop"
        );
    }

    #[test]
    fn foto_nitida_revelada_entra_na_lamina_parada() {
        // Bug da beta 10.2: com a janela parada nenhum quadro novo desenhava, e a foto nítida da
        // lâmina atual nunca entrava (a miniatura ficava esticada para sempre). `reveal_arrived`
        // revela de uma vez o que já chegou.
        let mut images = Images::new_for_test();
        images.reveal.gate(true);
        let (id, img) = foto();
        images.screens.insert(id, img);
        assert!(images.sharp(id).is_none());
        images.reveal_arrived(&[id]);
        assert!(images.sharp(id).is_some());
    }

    #[test]
    fn reveal_arrived_nao_revela_o_que_nao_chegou() {
        let mut images = Images::new_for_test();
        images.reveal.gate(true);
        let (id, _) = foto();
        images.reveal_arrived(&[id]);
        assert!(images.sharp(id).is_none());
    }

    #[test]
    fn lamina_nova_mostra_a_foto_que_ja_esta_na_memoria() {
        // O caso da conferência: criar uma lâmina e arrastar fotos que já têm a imagem de tela
        // (lidas na importação). Nada "chega" depois, então o gate nunca abria e a lâmina nova
        // ficava na miniatura para sempre; a anterior melhorava ao deixar de ser a atual.
        let mut images = Images::new_for_test();
        images.reveal.gate(true);
        let spec = lamina_core::AlbumSpec::new(
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Dpi::new(300).unwrap(),
        )
        .unwrap();
        let mut project = lamina_core::Project::new("teste", spec);
        let id = project.add_photo("foto.jpg", 10, 10);
        let spread = project.add_spread();
        let rect = RelRect::new(0.05, 0.05, 0.9, 0.9).unwrap();
        project
            .add_frame(
                spread,
                rect,
                FrameContent::Photo {
                    photo: id,
                    crop: Crop::default(),
                },
            )
            .unwrap();
        let pixels = SharedPixelBuffer::<Rgba8Pixel>::new(1, 1);
        images.screens.insert(id, Image::from_rgba8(pixels));
        // A navegação esvazia o revelado; a lâmina parada pede as imagens e elas entram.
        images.reset_reveal();
        assert!(images.sharp(id).is_none());
        let _ = images.spread(&project, 0);
        assert!(
            images.sharp(id).is_some(),
            "a foto nítida ficou presa no gate"
        );
    }

    #[test]
    fn deslizando_o_gate_continua() {
        let mut images = Images::new_for_test();
        images.reveal.gate(true);
        images.start_slide();
        let spec = lamina_core::AlbumSpec::new(
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Dpi::new(300).unwrap(),
        )
        .unwrap();
        let project = lamina_core::Project::new("teste", spec);
        let (id, img) = foto();
        images.screens.insert(id, img);
        let _ = images.spread(&project, 0);
        assert!(
            images.sharp(id).is_none(),
            "no deslize quem revela é reveal_next"
        );
    }

    #[test]
    fn foto_da_vista_tambem_entra_na_lamina() {
        // O caso exato da conferência: a foto foi clicada na grade (a vista a pediu) e depois
        // usada na lâmina. Antes, a chegada era desviada só para a vista e a lâmina ficava na
        // miniatura para sempre.
        let mut images = Images::new_for_test();
        images.reveal.gate(true);
        let spec = lamina_core::AlbumSpec::new(
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Dpi::new(300).unwrap(),
        )
        .unwrap();
        let mut project = lamina_core::Project::new("teste", spec);
        let id = project.add_photo("foto.jpg", 10, 10);
        let spread = project.add_spread();
        let rect = RelRect::new(0.05, 0.05, 0.9, 0.9).unwrap();
        project
            .add_frame(
                spread,
                rect,
                FrameContent::Photo {
                    photo: id,
                    crop: Crop::default(),
                },
            )
            .unwrap();
        // A vista pede a foto; a imagem chega do trabalhador.
        images.view_asked.insert(id);
        let pixels = SharedPixelBuffer::<Rgba8Pixel>::new(1, 1);
        images.screen_arrived(images.epoch, id, Some(pixels));
        assert!(
            images.sharp(id).is_some(),
            "a imagem da vista não chegou à lâmina"
        );
    }
}

