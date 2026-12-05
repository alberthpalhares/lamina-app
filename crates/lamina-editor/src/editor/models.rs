//! Modelos do fotógrafo pelo editor (spec MD): o arquivo dos modelos, salvar a lâmina atual,
//! renomear e apagar levando junto as marcas de favorito e rejeitado.

use lamina_layout::{SpreadModel, model_key};

use super::Editor;
use crate::models::{ModelError, ModelsStore, model_from_spread};

impl Editor {
    pub fn models(&self) -> &[SpreadModel] {
        self.models.all()
    }

    /// Usa os modelos deste arquivo; o aviso de leitura, se houver, vira aviso da janela.
    pub fn set_models(&mut self, mut store: ModelsStore) {
        if let Some(warning) = store.warning.take() {
            self.notice = Some(warning);
        }
        self.models = store;
        self.lists.borrow_mut().clear();
    }

    pub fn model_exists(&self, name: &str) -> bool {
        self.models.exists(name)
    }

    /// A lâmina atual pode virar modelo? (tem quadro de foto; regra 1)
    pub fn can_save_model(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| model_from_spread(s.project(), s.current(), "x").is_ok())
    }

    /// Salva a lâmina atual como o modelo `name` (substitui um de mesmo nome).
    pub fn save_model(&mut self, name: &str) -> Result<(), ModelError> {
        let s = self.session.as_ref().ok_or(ModelError::NoPhotoFrame)?;
        let model = model_from_spread(s.project(), s.current(), name)?;
        self.models.save(model)?;
        self.lists.borrow_mut().clear();
        Ok(())
    }

    /// Renomeia o modelo; as marcas de favorito e rejeitado vão junto (regra 5).
    pub fn rename_model(&mut self, old: &str, new: &str) -> Result<bool, ModelError> {
        if !self.models.rename(old, new)? {
            return Ok(false);
        }
        let prefs = &mut self.prefs.prefs;
        for mirrored in [false, true] {
            let (from, to) = (
                model_key(old, mirrored, false),
                model_key(new.trim(), mirrored, false),
            );
            for set in [&mut prefs.favorites, &mut prefs.rejected] {
                if set.remove(&from) {
                    set.insert(to.clone());
                }
            }
        }
        self.after_models_change();
        Ok(true)
    }

    /// Oculta um modelo de fábrica (spec RM, regra 8): sai da faixa e do painel; restaurar traz
    /// de volta. `true` = mudou.
    pub fn hide_factory_model(&mut self, name: &str) -> bool {
        for mirrored in [false, true] {
            let key = model_key(name, mirrored, true);
            self.prefs.prefs.hide(&key);
        }
        self.lists.borrow_mut().clear();
        self.save_prefs();
        true
    }

    /// Restaura os modelos de fábrica (spec RM, regra 7). `true` = havia algo a restaurar.
    pub fn restore_factory_models(&mut self) -> bool {
        let had = !self.prefs.prefs.hidden.is_empty()
            || self
                .prefs
                .prefs
                .favorites
                .iter()
                .any(|k| k.starts_with("fabrica:"))
            || self
                .prefs
                .prefs
                .rejected
                .iter()
                .any(|k| k.starts_with("fabrica:"));
        self.prefs.prefs.restore_factory();
        self.lists.borrow_mut().clear();
        self.save_prefs();
        had
    }

    /// Há modelos de fábrica ocultos ou marcados (o "Restaurar" vale)?
    pub fn can_restore_factory(&self) -> bool {
        !self.prefs.prefs.hidden.is_empty()
            || self
                .prefs
                .prefs
                .favorites
                .iter()
                .any(|k| k.starts_with("fabrica:"))
            || self
                .prefs
                .prefs
                .rejected
                .iter()
                .any(|k| k.starts_with("fabrica:"))
    }

    /// Um nome de cópia de fábrica já existe (entre os meus e na fábrica; spec RM, regra 8)?
    pub fn factory_copy_exists(&self, name: &str) -> bool {
        self.model_exists(name)
            || lamina_layout::factory::factory_models_all()
                .iter()
                .any(|m| m.name == name)
    }

    /// Salva o desenho do modelo de fábrica `source` como um modelo do fotógrafo `name` (spec RM,
    /// regra 8: "Salvar como cópia…").
    pub fn save_factory_copy(&mut self, source: &str, name: &str) -> Result<(), ModelError> {
        let found = lamina_layout::factory::factory_models_all()
            .into_iter()
            .find(|m| m.name == source)
            .ok_or(ModelError::NotFound)?;
        let mut copy = found.clone();
        copy.factory = false;
        copy.name = name.trim().to_owned();
        self.models.save(copy)?;
        self.lists.borrow_mut().clear();
        Ok(())
    }

    /// Apaga o modelo e as marcas dele.
    pub fn remove_model(&mut self, name: &str) -> Result<bool, ModelError> {
        if !self.models.remove(name)? {
            return Ok(false);
        }
        let prefs = &mut self.prefs.prefs;
        for mirrored in [false, true] {
            let key = model_key(name, mirrored, false);
            prefs.favorites.remove(&key);
            prefs.rejected.remove(&key);
        }
        self.after_models_change();
        Ok(true)
    }

    fn after_models_change(&mut self) {
        self.lists.borrow_mut().clear();
        if let Err(message) = self.prefs.save() {
            self.notice = Some(message);
        }
    }
}

/// Uma linha da lista do painel de gerenciamento (spec RM, seção 3): o rótulo do grupo (só na
/// primeira de cada grupo), o nome do modelo, se é de fábrica e se é favorito.
///
/// Auditoria de 2026-11-11 (A2): a decisão da lista morava no binário (busca, ordenação,
/// agrupamento e marcação). Ela migrou para cá; a janela só traduz para a tela.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelRowInfo {
    pub group_title: String,
    pub name: String,
    pub factory: bool,
    pub favorite: bool,
    /// Quantos quadros de foto o modelo tem (a miniatura usa os retângulos deles).
    pub slots: usize,
    /// Os retângulos dos quadros, em frações do corte (para a miniatura na janela).
    pub rects: Vec<lamina_core::RelRect>,
}

/// As linhas do painel de gerenciamento filtradas pela busca: os modelos do fotógrafo, depois os
/// de fábrica visíveis, agrupados pela quantidade de fotos, em ordem alfabética dentro do grupo
/// (spec RM, seção 3; auditoria de 2026-11-11, A2 — a decisão da lista era do binário).
pub fn model_rows(editor: &Editor, search: &str) -> Vec<ModelRowInfo> {
    let needle = search.trim().to_lowercase();
    let matches = |name: &str, group: usize| {
        needle.is_empty() || name.to_lowercase().contains(&needle) || needle == group.to_string()
    };
    let mut mine: Vec<_> = editor
        .models()
        .iter()
        .map(|m| {
            (
                m.slots.len(),
                m.name.clone(),
                m.slots.iter().map(|s| s.rect).collect::<Vec<_>>(),
            )
        })
        .collect();
    mine.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut factory: Vec<_> = lamina_layout::factory::factory_models_all()
        .into_iter()
        .filter(|m| {
            !editor
                .preferences()
                .hidden
                .contains(&model_key(&m.name, false, true))
        })
        .map(|m| {
            (
                m.slots.len(),
                m.name,
                m.slots.iter().map(|s| s.rect).collect::<Vec<_>>(),
            )
        })
        .collect();
    factory.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out = Vec::new();
    let mut last_group = 0;
    let mut push = |group: usize,
                    name: &str,
                    factory: bool,
                    favorite: bool,
                    rects: Vec<lamina_core::RelRect>| {
        let group_title = if group != last_group {
            format!("{group} {}", if group == 1 { "foto" } else { "fotos" })
        } else {
            String::new()
        };
        last_group = group;
        out.push(ModelRowInfo {
            group_title,
            name: name.to_owned(),
            factory,
            favorite,
            slots: rects.len(),
            rects,
        });
    };
    for (group, name, rects) in mine {
        if matches(&name, group) {
            let key = model_key(&name, false, false);
            push(
                group,
                &name,
                false,
                editor.preferences().favorites.contains(&key),
                rects,
            );
        }
    }
    for (group, name, rects) in factory {
        if matches(&name, group) {
            let key = model_key(&name, false, true);
            push(
                group,
                &name,
                true,
                editor.preferences().favorites.contains(&key),
                rects,
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Editor sem sessão (como o painel abre com a tela inicial por trás); a store sem arquivo
    /// vive só na memória.
    fn editor() -> Editor {
        Editor::with_prefs(crate::prefs_store::PrefsStore::default())
    }

    #[test]
    fn a_lista_agrupa_por_fotos_em_ordem() {
        let rows = model_rows(&editor(), "");
        assert!(!rows.is_empty(), "a fábrica sempre aparece");
        // A primeira de cada grupo traz o rótulo; as demais do mesmo grupo, não.
        let mut last_group = String::new();
        for row in &rows {
            if row.group_title.is_empty() {
                continue;
            }
            assert_ne!(row.group_title, last_group, "grupo repetido sem mudar");
            last_group = row.group_title.clone();
        }
        // A busca por um nome de fábrica deixa as outras de fora.
        let found = model_rows(&editor(), &rows[0].name);
        assert!(found.iter().all(|r| r.name.contains(&rows[0].name)));
    }

    #[test]
    fn o_rotulo_do_grupo_diz_foto_no_singular() {
        let rows = model_rows(&editor(), "");
        // Algum grupo de uma foto (a fábrica tem modelos de 1 a várias fotos).
        if let Some(first) = rows.iter().find(|r| r.slots == 1) {
            assert!(
                first.group_title.is_empty() || first.group_title == "1 foto",
                "{}",
                first.group_title
            );
        }
    }

    #[test]
    fn modelos_ocultos_de_fabrica_nao_aparecem() {
        let mut editor = editor();
        let all = model_rows(&editor, "");
        let Some(factory) = all.iter().find(|r| r.factory) else {
            return;
        };
        editor.hide_factory_model(&factory.name);
        let after = model_rows(&editor, "");
        assert!(after.iter().all(|r| r.name != factory.name));
    }
}
