//! O navegador de fotos do painel (spec A2, bloco 6; specs JP, OF e LV): qual lista mostrar, em
//! que ordem e qual foto está selecionada. A lista só é refeita quando precisa — outro álbum,
//! outro filtro, outro critério, ou fotos que mudaram nas lâminas; na ordem personalizada, também
//! quando a ordem do álbum muda. Pura: a janela desenha o que esta decide.

use std::sync::Arc;

use lamina_core::{PhotoId, Project};

use crate::ordering::SortBy;
use crate::photos::{Filter, PhotoItem, photo_list_sorted, same_photo_list};

/// O navegador: a lista mostrada, de que álbum/filtro/critério ela veio, e a selecionada.
#[derive(Debug, Default)]
pub struct PhotoBrowser {
    list: Vec<PhotoItem>,
    /// De que álbum e filtro veio `list`: mexer num quadro não refaz a lista (spec LV, regra 6).
    list_from: Option<(Arc<Project>, Filter, SortBy)>,
    selected: Option<PhotoId>,
}

impl PhotoBrowser {
    /// A lista mostrada agora, refeita só se o álbum, o filtro, o critério ou as fotos nas lâminas
    /// mudaram (na ordem personalizada, também a ordem do álbum). Devolve se foi refeita.
    pub fn shown(&mut self, project: &Arc<Project>, filter: Filter, sort: SortBy) -> bool {
        let same = self
            .list_from
            .as_ref()
            .is_some_and(|(from, seen, seen_sort)| {
                *seen == filter
                    && *seen_sort == sort
                    && same_photo_list(from, project)
                    && (sort != SortBy::Custom || from.photo_order == project.photo_order)
            });
        if !same {
            self.list = photo_list_sorted(project, filter, sort);
        }
        self.list_from = Some((project.clone(), filter, sort));
        !same
    }

    /// As fotos na ordem em que o painel mostra agora.
    pub fn photos(&self) -> Vec<PhotoId> {
        self.list.iter().map(|p| p.id).collect()
    }

    /// A foto da posição `i` da lista mostrada.
    pub fn at(&self, i: usize) -> Option<PhotoId> {
        self.list.get(i).map(|p| p.id)
    }

    /// Quantas fotos o painel mostra agora.
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// A lista mostrada (para as linhas da janela).
    pub fn items(&self) -> &[PhotoItem] {
        &self.list
    }

    /// A foto selecionada, se ainda está na lista: a posição dela.
    pub fn select(&mut self, id: Option<PhotoId>) {
        self.selected = id;
    }

    /// A posição da selecionada na lista mostrada, ou `None` se ela saiu da lista.
    pub fn selected_index(&self) -> Option<usize> {
        let id = self.selected?;
        self.list.iter().position(|p| p.id == id)
    }

    /// Esquece a seleção (álbum novo).
    pub fn clear_selection(&mut self) {
        self.selected = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: (u32, u32) = (3000, 2000);
    const V: (u32, u32) = (2000, 3000);

    fn album() -> Arc<Project> {
        let spec = lamina_core::AlbumSpec::new(
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Mm::from_cm(20.0),
            lamina_core::Dpi::new(300).unwrap(),
        )
        .unwrap()
        .with_safe_margin(lamina_core::Mm(10.0))
        .unwrap();
        let mut project = Project::new("teste", spec);
        for (i, (w, h)) in [H, H, V].iter().enumerate() {
            project.add_photo(format!("f{i:02}.jpg"), *w, *h);
        }
        let built = lamina_layout::auto_build(&project, 2, &lamina_layout::BuildOptions::default())
            .unwrap()
            .project;
        Arc::new(built)
    }

    #[test]
    fn a2_b17_a_lista_mostrada_nao_e_refeita_sem_motivo() {
        let mut b = PhotoBrowser::default();
        let project = album();
        assert!(
            b.shown(&project, Filter::All, SortBy::Capture),
            "a primeira vez refaz"
        );
        assert!(
            !b.shown(&project, Filter::All, SortBy::Capture),
            "sem mudança, não refaz"
        );
    }

    #[test]
    fn a2_b18_outro_filtro_refaz_a_lista() {
        let mut b = PhotoBrowser::default();
        let project = album();
        b.shown(&project, Filter::All, SortBy::Capture);
        let all = b.count();
        assert!(
            b.shown(&project, Filter::Unused, SortBy::Capture),
            "o filtro mudou"
        );
        assert!(b.count() <= all, "só as não usadas");
        assert!(b.items().iter().all(|p| p.uses == 0));
    }

    #[test]
    fn a2_b19_outro_criterio_refaz_a_lista() {
        let mut b = PhotoBrowser::default();
        let project = album();
        b.shown(&project, Filter::All, SortBy::Capture);
        assert!(
            b.shown(&project, Filter::All, SortBy::Name),
            "o critério mudou"
        );
        let names: Vec<&str> = b.items().iter().map(|p| p.name.as_str()).collect();
        let mut sorted = names.clone();
        sorted.sort_by_key(|n| n.to_lowercase());
        assert_eq!(names, sorted, "na ordem alfabética");
    }

    #[test]
    fn a2_b20_na_ordem_personalizada_mexer_na_ordem_refaz_a_lista() {
        let mut b = PhotoBrowser::default();
        let project = album();
        // A ordem personalizada do álbum: f02, f00, f01.
        let mut ordered = (*project).clone();
        ordered.photo_order = ordered.photos.iter().rev().map(|p| p.id).collect();
        let ordered = Arc::new(ordered);
        b.shown(&ordered, Filter::All, SortBy::Custom);
        // A ordem do álbum muda sem mexer nas lâminas.
        let mut moved = (*ordered).clone();
        moved.photo_order.reverse();
        let moved = Arc::new(moved);
        assert!(
            b.shown(&moved, Filter::All, SortBy::Custom),
            "a ordem personalizada mudou: refaz"
        );
    }

    #[test]
    fn a2_b21_a_foto_selecionada_acompanha_a_lista() {
        let mut b = PhotoBrowser::default();
        let project = album();
        b.shown(&project, Filter::All, SortBy::Capture);
        let first = b.at(0).unwrap();
        b.select(Some(first));
        assert_eq!(b.selected_index(), Some(0));
        // O filtro tira a selecionada da lista: não há selecionada.
        b.shown(&project, Filter::Unused, SortBy::Capture);
        if b.items().iter().all(|p| p.id != first) {
            assert_eq!(
                b.selected_index(),
                None,
                "a que saiu da lista não fica selecionada"
            );
        }
    }
}
