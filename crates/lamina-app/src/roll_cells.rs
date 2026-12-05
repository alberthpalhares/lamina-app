//! As linhas do rolo na janela (spec RL, regra 9; resultado do G0): o modelo Slint e a execução
//! das decisões da política do editor (`motion::RollColumns`). A política — que linhas ficam, qual
//! coluna sobe neste quadro, qual é devolvida — é do editor (spec A2, bloco 4); aqui ficam o
//! `VecModel`, as imagens e o aviso de cada lâmina.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::rc::Rc;

use lamina_core::SpreadId;
use lamina_editor::motion::{ColumnStep, PendingColumn, RollColumns, StoredImage};
use slint::{Image, Model, VecModel};

use crate::RollCell;
use crate::images::Pixels;

/// Uma imagem guardada: a chave (revisão, nível e largura) e as colunas.
#[derive(Debug, Clone)]
pub struct Stored {
    pub key: (u64, u8, u32),
    pub columns: Vec<Pixels>,
}

/// O modelo do rolo na janela: a política do editor decide, este executa no `VecModel`.
pub struct Cells {
    model: Rc<VecModel<RollCell>>,
    policy: RollColumns,
    version: i32,
    /// Quantas colunas subiram (para o `LAMINA_TEMPOS`).
    pub uploads: usize,
}

impl Cells {
    pub fn new() -> Self {
        Cells {
            model: Rc::new(VecModel::default()),
            policy: RollColumns::new(),
            version: 0,
            uploads: 0,
        }
    }

    pub fn model(&self) -> slint::ModelRc<RollCell> {
        slint::ModelRc::from(self.model.clone())
    }

    /// Esquece tudo (álbum novo).
    pub fn clear(&mut self) {
        self.model.set_vec(Vec::new());
        self.policy = RollColumns::new();
    }

    /// Leva o modelo às lâminas `keep` (as que ficam) e `want` (as que entram), com `order` dando
    /// a lâmina de cada posição e `warned` o aviso de cada uma.
    pub fn sync(
        &mut self,
        (keep, want): (RangeInclusive<usize>, RangeInclusive<usize>),
        order: &[SpreadId],
        warned: &[bool],
    ) {
        let before: Vec<(usize, SpreadId)> = self.policy.rows().to_vec();
        let far = self.policy.sync((keep, want.clone()), order);
        // As linhas que saíram saem do modelo (na ordem, como o row_ops faria).
        let after = self.policy.rows().to_vec();
        let mut i = 0;
        for (index, spread) in &before {
            if after.iter().any(|(j, s)| j == index && s == spread) {
                i += 1;
            } else {
                self.model.remove(i);
            }
        }
        // As que ficaram além da textura soltam a imagem (a linha fica, em branco).
        for spread in far {
            self.blank_row(spread);
        }
        // As linhas novas entram em branco, na posição que a política lhes deu.
        for (r, (index, _)) in after.iter().enumerate() {
            if r >= self.model.row_count() {
                self.model.push(blank(*index, warned.get(*index).copied()));
            }
        }
        // O aviso de cada linha que ficou pode ter mudado.
        for (r, (index, _)) in after.iter().enumerate() {
            let warning = warned.get(*index).copied().unwrap_or(false);
            if let Some(mut cell) = self.model.row_data(r)
                && cell.warning != warning
            {
                cell.warning = warning;
                self.model.set_row_data(r, cell);
            }
        }
    }

    /// Tira as colunas da lâmina `spread` (a imagem saiu da memória).
    pub fn forget(&mut self, spread: SpreadId) {
        self.policy.forget(spread);
        self.blank_row(spread);
    }

    /// Depois de um quadro desenhado: executa o passo da política (uma coluna por quadro).
    /// Devolve se uma coluna nova entrou.
    pub fn frame(
        &mut self,
        store: &BTreeMap<SpreadId, Stored>,
        seen: &dyn Fn(usize, usize, usize) -> bool,
        near: &dyn Fn(usize) -> f64,
    ) -> bool {
        let stored = |spread: SpreadId| {
            store.get(&spread).map(|s| StoredImage {
                key: s.key,
                columns: s.columns.len(),
            })
        };
        match self.policy.frame(seen, near, &stored) {
            ColumnStep::Wait => false,
            ColumnStep::Upload(p) => {
                self.assign(store, p);
                true
            }
            ColumnStep::Swap { returned, uploaded } => {
                self.unset(returned);
                self.assign(store, uploaded);
                true
            }
            ColumnStep::Return(p) => {
                self.unset(p);
                false
            }
        }
    }

    fn row_of(&self, spread: SpreadId) -> Option<usize> {
        self.policy.rows().iter().position(|(_, s)| *s == spread)
    }

    fn blank_row(&mut self, spread: SpreadId) {
        let Some(r) = self.row_of(spread) else {
            return;
        };
        let (index, _) = self.policy.rows()[r];
        let warning = self.model.row_data(r).map(|c| c.warning);
        self.model.set_row_data(r, blank(index, warning));
    }

    fn assign(&mut self, store: &BTreeMap<SpreadId, Stored>, p: PendingColumn) {
        let (Some(r), Some(s)) = (self.row_of(p.spread), store.get(&p.spread)) else {
            return;
        };
        let Some(pixels) = s.columns.get(p.column) else {
            return;
        };
        let Some(mut cell) = self.model.row_data(r) else {
            return;
        };
        self.version += 1;
        let width: u32 = s.columns.iter().map(Pixels::width).sum();
        cell.iw = i32::try_from(width).unwrap_or(1);
        set_column(
            &mut cell,
            p.column,
            Image::from_rgba8(pixels.clone()),
            self.version,
        );
        self.model.set_row_data(r, cell);
        self.uploads += 1;
    }

    fn unset(&mut self, p: PendingColumn) {
        let Some(r) = self.row_of(p.spread) else {
            return;
        };
        if let Some(mut cell) = self.model.row_data(r) {
            set_column(&mut cell, p.column, Image::default(), 0);
            self.model.set_row_data(r, cell);
        }
    }
}

fn blank(index: usize, warning: Option<bool>) -> RollCell {
    RollCell {
        index: i32::try_from(index).unwrap_or(0),
        iw: 1,
        warning: warning.unwrap_or(false),
        ..RollCell::default()
    }
}

fn set_column(cell: &mut RollCell, k: usize, img: Image, version: i32) {
    match k {
        0 => (cell.c0, cell.v0) = (img, version),
        1 => (cell.c1, cell.v1) = (img, version),
        2 => (cell.c2, cell.v2) = (img, version),
        3 => (cell.c3, cell.v3) = (img, version),
        4 => (cell.c4, cell.v4) = (img, version),
        _ => (cell.c5, cell.v5) = (img, version),
    }
}

#[cfg(test)]
mod tests {
    use lamina_core::{AlbumSpec, Dpi, Mm, Project};
    use slint::{Rgba8Pixel, SharedPixelBuffer};

    use super::*;

    fn ids(count: usize) -> Vec<SpreadId> {
        let spec = AlbumSpec::new(Mm::from_cm(30.0), Mm::from_cm(30.0), Dpi::new(300).unwrap());
        let mut project = Project::new("teste", spec.unwrap());
        (0..count).map(|_| project.add_spread()).collect()
    }

    #[test]
    fn rl_b1_linhas_do_rolo_so_com_a_imagem_e_uma_coluna_por_quadro() {
        let order = ids(75);
        let mut cells = Cells::new();
        cells.sync((2..=8, 3..=7), &order, &[false; 75]);
        let model = cells.model();
        let rows: Vec<i32> = (0..model.row_count())
            .filter_map(|r| model.row_data(r))
            .map(|c| c.index)
            .collect();
        assert_eq!(rows, vec![3, 4, 5, 6, 7], "as visíveis e uma de cada lado");
        // A lâmina 6 (índice 5) tem uma imagem de 3 colunas; a porta põe uma coluna por quadro.
        let column = SharedPixelBuffer::<Rgba8Pixel>::new(350, 10);
        let store = BTreeMap::from([(
            order[5],
            Stored {
                key: (1, 1, 1050),
                columns: vec![column.clone(), column.clone(), column],
            },
        )]);
        let seen = |_: usize, _: usize, _: usize| true;
        let near = |i: usize| (i as f64 - 5.0).abs();
        let mut uploads = 0;
        while cells.frame(&store, &seen, &near) {
            uploads += 1;
            assert_eq!(cells.uploads, uploads, "uma coluna por quadro");
        }
        assert_eq!(uploads, 3);
        let cell = (0..model.row_count())
            .filter_map(|r| model.row_data(r))
            .find(|c| c.index == 5)
            .unwrap();
        assert_eq!(
            (cell.iw, cell.v0 > 0, cell.v2 > 0, cell.v3),
            (1050, true, true, 0)
        );
        // Rolou para longe: as linhas saem, e a imagem continua no Rust (no `store`).
        cells.sync((28..=32, 29..=31), &order, &[false; 75]);
        assert_eq!(model.row_count(), 3);
    }
}
