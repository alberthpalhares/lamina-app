//! A política de revelação das fotos nítidas (spec A2, bloco 5; o fix da beta 10.2): com a lâmina
//! viva e parada, as fotos nítidas que já chegaram entram uma por quadro desenhado, na ordem da
//! lâmina; durante o deslize nada entra; com a janela parada, as que já estão na memória entram de
//! uma vez (senão a lâmina ficava na miniatura para sempre). Pura: a janela guarda as imagens e
//! executa o que esta decide.

use std::collections::HashSet;

use lamina_core::PhotoId;

/// A revelação da lâmina viva: o portão (uma por quadro), o deslize em curso e o que já entrou.
#[derive(Debug, Default)]
pub struct Reveal {
    /// O portão está ligado (a lâmina viva do rolo): uma foto por quadro.
    gated: bool,
    sliding: bool,
    revealed: HashSet<PhotoId>,
}

impl Reveal {
    /// Liga o portão: as fotos nítidas da lâmina viva entram uma por quadro.
    pub fn gate(&mut self, on: bool) {
        self.gated = on;
    }

    /// Outra lâmina viva: as fotos voltam a entrar uma por quadro.
    pub fn reset(&mut self) {
        self.revealed.clear();
    }

    /// A próxima foto de `ids` que já chegou (`arrived`) e ainda não entrou. `None` se o portão
    /// está desligado, se há deslize em curso, ou se nenhuma espera.
    pub fn next(&mut self, ids: &[PhotoId], arrived: &dyn Fn(PhotoId) -> bool) -> Option<PhotoId> {
        if !self.gated || self.sliding {
            return None;
        }
        let id = *ids
            .iter()
            .find(|id| arrived(**id) && !self.revealed.contains(id))?;
        self.revealed.insert(id);
        Some(id)
    }

    /// Com a janela parada: revela de uma vez as de `ids` que já chegaram (sem o passo de uma por
    /// quadro — nenhum quadro novo desenharia para abri-las).
    pub fn arrived(&mut self, ids: &[PhotoId], arrived: &dyn Fn(PhotoId) -> bool) {
        for id in ids {
            if arrived(*id) {
                self.revealed.insert(*id);
            }
        }
    }

    /// A foto entrou por outro caminho (a prévia da vista): marca como revelada.
    pub fn mark(&mut self, id: PhotoId) {
        self.revealed.insert(id);
    }

    /// A lâmina começou a deslizar.
    pub fn start_slide(&mut self) {
        self.sliding = true;
    }

    /// O deslize terminou.
    pub fn end_slide(&mut self) {
        self.sliding = false;
    }

    /// Já entrou? (a janela não desenha de novo o que já está na tela)
    pub fn is_revealed(&self, id: PhotoId) -> bool {
        self.revealed.contains(&id)
    }

    /// Há deslize em curso?
    pub fn is_sliding(&self) -> bool {
        self.sliding
    }

    /// A foto nítida pode aparecer na lâmina grande agora: com o portão desligado, sempre; com
    /// ele ligado, só depois de revelada.
    pub fn shows(&self, id: PhotoId) -> bool {
        !self.gated || self.revealed.contains(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Três fotos de um projeto (os ids vêm do documento, não se fabricam).
    fn ids(n: u32) -> Vec<PhotoId> {
        let spec = lamina_core::AlbumSpec::new(
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Dpi::new(300).unwrap(),
        )
        .unwrap();
        let mut project = lamina_core::Project::new("teste", spec);
        for i in 0..n {
            project.add_photo(format!("f{i}.jpg"), 3000, 2000);
        }
        project.photos.iter().map(|p| p.id).collect()
    }

    #[test]
    fn a2_b12_a_foto_que_nao_chegou_nao_e_revelada() {
        let mut r = Reveal::default();
        r.gate(true);
        let list = ids(3);
        // Só a segunda já chegou.
        let arrived = |id: PhotoId| id == list[1];
        assert_eq!(r.next(&list, &arrived), Some(list[1]));
        // As outras não chegaram: nada mais sai.
        assert_eq!(r.next(&list, &arrived), None);
    }

    #[test]
    fn a2_b13_durante_o_deslize_nada_e_revelado() {
        let mut r = Reveal::default();
        r.gate(true);
        let list = ids(3);
        let arrived = |_: PhotoId| true;
        r.start_slide();
        assert_eq!(r.next(&list, &arrived), None, "deslizando, nada entra");
        r.end_slide();
        assert_eq!(
            r.next(&list, &arrived),
            Some(list[0]),
            "parado, entra de novo"
        );
    }

    #[test]
    fn a2_b14_a_ordem_da_revelacao_e_a_da_lamina() {
        let mut r = Reveal::default();
        r.gate(true);
        let list = ids(3);
        let arrived = |_: PhotoId| true;
        assert_eq!(r.next(&list, &arrived), Some(list[0]));
        assert_eq!(r.next(&list, &arrived), Some(list[1]));
        assert_eq!(r.next(&list, &arrived), Some(list[2]));
        assert_eq!(r.next(&list, &arrived), None, "todas entraram");
    }

    #[test]
    fn a2_b15_com_a_janela_parada_as_que_chegaram_entram_de_uma_vez() {
        let mut r = Reveal::default();
        r.gate(true);
        let list = ids(3);
        // Duas já chegaram (pela prévia da grade); a terceira não.
        let arrived = |id: PhotoId| id != list[2];
        r.arrived(&list, &arrived);
        assert!(r.is_revealed(list[0]));
        assert!(r.is_revealed(list[1]));
        assert!(!r.is_revealed(list[2]), "a que não chegou fica de fora");
        // O portão não as devolve: já entraram.
        assert_eq!(r.next(&list, &arrived), None);
    }

    #[test]
    fn a2_b16_outra_lamina_viva_recomeca_a_revelacao() {
        let mut r = Reveal::default();
        r.gate(true);
        let list = ids(3);
        let arrived = |_: PhotoId| true;
        assert_eq!(r.next(&list, &arrived), Some(list[0]));
        r.reset();
        assert_eq!(
            r.next(&list, &arrived),
            Some(list[0]),
            "a lâmina nova recomeça"
        );
    }
}
