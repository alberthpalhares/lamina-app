//! A política de colunas do rolo (spec RL, regra 9; resultado do G0): no máximo uma coluna de
//! imagem nova entra por quadro desenhado, a coluna à vista sem imagem vem primeiro, e a de fora
//! da vista sobe antes de aparecer (e é devolvida se surgir uma à vista). O envio só conta como
//! feito quando sai num quadro com a coluna à vista. Pura, sem janela: a mesma sequência de
//! quadros dá sempre as mesmas decisões. O `Cells` do `lamina-app` executa as decisões no modelo
//! Slint (spec A2, bloco 4).

use std::ops::RangeInclusive;

use lamina_core::SpreadId;

/// A margem de retenção de linhas além da faixa de textura: as linhas ficam no modelo até
/// passarem da vista por esta margem (regra 9).
pub const KEEP_MARGIN: usize = 2;

/// Uma imagem guardada por lâmina, do lado de quem decide: a chave (revisão, nível, largura) e
/// quantas colunas ela tem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredImage {
    pub key: (u64, u8, u32),
    pub columns: usize,
}

/// O que o executor faz num quadro desenhado (spec RL, regra 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnStep {
    /// Nada sobe: a porta está ocupada ou não há coluna esperando.
    Wait,
    /// Uma coluna nova entra no modelo.
    Upload(PendingColumn),
    /// A coluna de fora da vista é devolvida (sai do modelo) e outra entra no lugar.
    Swap {
        returned: PendingColumn,
        uploaded: PendingColumn,
    },
    /// Só a devolução: a coluna de fora sai e nenhuma entra.
    Return(PendingColumn),
}

/// O envio de uma coluna que ainda não saiu num quadro desenhado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingColumn {
    pub spread: SpreadId,
    pub column: usize,
    pub offscreen: bool,
}

/// A política do rolo: as linhas que existem (índice e lâmina) e o envio pendente. Quem executa
/// guarda as imagens e sobe a coluna escolhida no modelo da tela.
#[derive(Debug)]
pub struct RollColumns {
    rows: Vec<(usize, SpreadId)>,
    /// As colunas que cada linha já tem, pela chave da imagem (`None` = sem imagem).
    have: Vec<[Option<(u64, u8, u32)>; 6]>,
    pending: Option<PendingColumn>,
    /// As lâminas que seguram textura: as visíveis ±1 (regra 9).
    want: Option<RangeInclusive<usize>>,
}

impl RollColumns {
    pub fn new() -> Self {
        RollColumns {
            rows: Vec::new(),
            have: Vec::new(),
            pending: None,
            want: None,
        }
    }

    /// As linhas que ficam: as de `keep` que continuam no lugar, com `want` entrando e as que
    /// passaram da margem saindo. Devolve as lâminas cujas colunas saíram (a imagem deixa a
    /// placa) e as que ficaram sem imagem guardada.
    pub fn sync(
        &mut self,
        (keep, want): (RangeInclusive<usize>, RangeInclusive<usize>),
        order: &[SpreadId],
    ) -> Vec<SpreadId> {
        let mut i = 0;
        while i < self.rows.len() {
            let (index, spread) = self.rows[i];
            let moved = order.get(index) != Some(&spread);
            if moved || !keep.contains(&index) {
                if self.pending.is_some_and(|p| p.spread == spread) {
                    self.pending = None;
                }
                self.rows.remove(i);
                self.have.remove(i);
            } else {
                i += 1;
            }
        }
        self.want = Some(want.clone());
        // Linhas que ficaram além de ±1 soltam a imagem (a textura sai da placa).
        let far: Vec<SpreadId> = self
            .rows
            .iter()
            .zip(&self.have)
            .filter(|((index, _), have)| !want.contains(index) && have.iter().any(Option::is_some))
            .map(|((_, spread), _)| *spread)
            .collect();
        for spread in &far {
            self.unset_all(*spread);
        }
        for index in want {
            let Some(spread) = order.get(index) else {
                continue;
            };
            if self.rows.iter().any(|(i, _)| *i == index) {
                continue;
            }
            self.rows.push((index, *spread));
            self.have.push([None; 6]);
        }
        far
    }

    /// Depois de um quadro desenhado: o envio pendente saiu? E, se a porta está livre, a próxima
    /// coluna. `seen(índice, coluna, total)` diz se a coluna está à vista; `near(índice)`, a
    /// distância ao centro; `stored` diz quantas colunas a imagem da lâmina tem e a chave dela.
    /// Devolve o que o executor faz neste quadro: a coluna que sobe, a que é devolvida, ou nada.
    pub fn frame(
        &mut self,
        seen: &dyn Fn(usize, usize, usize) -> bool,
        near: &dyn Fn(usize) -> f64,
        stored: &dyn Fn(SpreadId) -> Option<StoredImage>,
    ) -> ColumnStep {
        if let Some(p) = self.pending
            && self.row_of(p.spread).is_some_and(|r| {
                let (index, _) = self.rows[r];
                let columns = stored(self.rows[r].1).map_or(0, |s| s.columns);
                seen(index, p.column, columns)
            })
        {
            self.pending = None;
        }
        let visible = self.next(seen, near, stored, true);
        let mut returned = None;
        if let Some(p) = self.pending {
            if !(p.offscreen && visible.is_some()) {
                return ColumnStep::Wait;
            }
            // A coluna de fora da vista ainda não subiu: devolve e atende a que está à vista.
            self.unset(p.spread, p.column);
            self.pending = None;
            returned = Some(p);
        }
        let next = visible.or_else(|| self.next(seen, near, stored, false));
        let Some((spread, column, offscreen)) = next else {
            return match returned {
                Some(p) => ColumnStep::Return(p),
                None => ColumnStep::Wait,
            };
        };
        self.set_have(spread, column, stored);
        let p = PendingColumn {
            spread,
            column,
            offscreen,
        };
        self.pending = Some(p);
        match returned {
            Some(old) => ColumnStep::Swap {
                returned: old,
                uploaded: p,
            },
            None => ColumnStep::Upload(p),
        }
    }

    /// As linhas que existem agora, na ordem do modelo: (índice, lâmina).
    pub fn rows(&self) -> &[(usize, SpreadId)] {
        &self.rows
    }

    /// A coluna da lâmina saiu da memória (ou a imagem trocou): esquece o que ela tinha.
    pub fn forget(&mut self, spread: SpreadId) {
        if let Some(r) = self.rows.iter().position(|(_, s)| *s == spread) {
            self.have[r] = [None; 6];
        }
        if self.pending.is_some_and(|p| p.spread == spread) {
            self.pending = None;
        }
    }

    fn row_of(&self, spread: SpreadId) -> Option<usize> {
        self.rows.iter().position(|(_, s)| *s == spread)
    }

    fn have_of(&self, spread: SpreadId) -> Option<[Option<(u64, u8, u32)>; 6]> {
        self.rows
            .iter()
            .position(|(_, s)| *s == spread)
            .map(|r| self.have[r])
    }

    fn unset_all(&mut self, spread: SpreadId) {
        if let Some(r) = self.rows.iter().position(|(_, s)| *s == spread) {
            self.have[r] = [None; 6];
        }
    }

    fn unset(&mut self, spread: SpreadId, column: usize) {
        if let Some(r) = self.rows.iter().position(|(_, s)| *s == spread) {
            self.have[r][column] = None;
        }
    }

    fn set_have(
        &mut self,
        spread: SpreadId,
        column: usize,
        stored: &dyn Fn(SpreadId) -> Option<StoredImage>,
    ) {
        let Some(r) = self.rows.iter().position(|(_, s)| *s == spread) else {
            return;
        };
        let Some(s) = stored(spread) else {
            return;
        };
        if column < self.have[r].len() {
            self.have[r][column] = Some(s.key);
        }
    }

    /// A coluna sem a imagem guardada mais perto do centro, à vista ou fora dela.
    fn next(
        &self,
        seen: &dyn Fn(usize, usize, usize) -> bool,
        near: &dyn Fn(usize) -> f64,
        stored: &dyn Fn(SpreadId) -> Option<StoredImage>,
        visible: bool,
    ) -> Option<(SpreadId, usize, bool)> {
        let mut best: Option<(f64, SpreadId, usize)> = None;
        let want = self.want.clone();
        for (index, spread) in self
            .rows
            .iter()
            .filter(|(index, _)| want.as_ref().is_some_and(|w| w.contains(index)))
        {
            let Some(s) = stored(*spread) else {
                continue;
            };
            let have = self.have_of(*spread).unwrap_or([None; 6]);
            for (k, got) in have.iter().enumerate().take(s.columns) {
                let fits = *got != Some(s.key) && seen(*index, k, s.columns) == visible;
                let d = near(*index);
                if fits && best.is_none_or(|(bd, ..)| d < bd) {
                    best = Some((d, *spread, k));
                }
            }
        }
        best.map(|(_, spread, k)| (spread, k, !visible))
    }
}

impl Default for RollColumns {
    fn default() -> Self {
        Self::new()
    }
}

/// A margem de retenção aplicada: as linhas ficam da margem antes do começo da vista até a
/// margem depois do fim (regra 9).
pub fn keep_range(visible: &RangeInclusive<usize>) -> RangeInclusive<usize> {
    visible.start().saturating_sub(KEEP_MARGIN)..=visible.end() + KEEP_MARGIN
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(count: usize) -> Vec<SpreadId> {
        let spec = lamina_core::AlbumSpec::new(
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Mm::from_cm(30.0),
            lamina_core::Dpi::new(300).unwrap(),
        )
        .unwrap();
        let mut project = lamina_core::Project::new("teste", spec);
        (0..count).map(|_| project.add_spread()).collect()
    }

    /// A imagem de 3 colunas só da lâmina de índice 5 (como no rl_b1).
    fn stored_at(
        order: &[SpreadId],
        index: usize,
    ) -> impl Fn(SpreadId) -> Option<StoredImage> + '_ {
        let target = order[index];
        move |spread| {
            (spread == target).then_some(StoredImage {
                key: (1, 1, 1050),
                columns: 3,
            })
        }
    }

    #[test]
    fn a2_b6_so_as_laminas_a_vista_e_uma_de_cada_lado_ficam() {
        let order = ids(75);
        let mut cols = RollColumns::new();
        let far = cols.sync((2..=8, 3..=7), &order);
        assert!(
            far.is_empty(),
            "na primeira sincronização ninguém solta imagem"
        );
        let rows: Vec<usize> = cols.rows.iter().map(|(i, _)| *i).collect();
        assert_eq!(rows, vec![3, 4, 5, 6, 7], "as visíveis e uma de cada lado");
        // A lâmina 5 tem imagem; a 3 também.
        cols.set_have(order[5], 0, &stored_at(&order, 5));
        cols.set_have(order[3], 0, &stored_at(&order, 3));
        // Rolou um pouco: a 3 fica no modelo (keep começa em 2) mas sai da textura (want 3..=7 → 4..=8?).
        // Com keep 2..=8 e want 4..=8, a linha 3 fica além de want: solta a imagem.
        let far = cols.sync((2..=8, 4..=8), &order);
        assert_eq!(
            far,
            vec![order[3]],
            "a linha que ficou além da textura solta a imagem"
        );
        // Rolou para longe: as linhas saem inteiras.
        let far = cols.sync((28..=32, 29..=31), &order);
        assert!(far.is_empty(), "as linhas que saíram não aparecem em far");
        let rows: Vec<usize> = cols.rows.iter().map(|(i, _)| *i).collect();
        assert_eq!(rows, vec![29, 30, 31], "só as visíveis e uma de cada lado");
    }

    #[test]
    fn a2_b7_no_maximo_uma_coluna_nova_por_quadro() {
        let order = ids(20);
        let mut cols = RollColumns::new();
        cols.sync((2..=8, 3..=7), &order);
        let seen = |_: usize, _: usize, _: usize| true;
        let near = |i: usize| (f64::from(u32::try_from(i).unwrap_or(0)) - 5.0).abs();
        // Três colunas esperando: uma por quadro.
        let mut uploads = 0;
        while !matches!(
            cols.frame(&seen, &near, &stored_at(&order, 5)),
            ColumnStep::Wait
        ) {
            uploads += 1;
        }
        assert_eq!(uploads, 3, "uma coluna por quadro desenhado");
    }

    #[test]
    fn a2_b8_a_coluna_a_vista_vem_antes_da_de_fora() {
        let order = ids(20);
        let mut cols = RollColumns::new();
        cols.sync((2..=8, 3..=7), &order);
        // Duas lâminas com imagem: a 3 (ainda fora da vista) e a 5 (à vista).
        let (s3, s5) = (order[3], order[5]);
        let stored = move |spread: SpreadId| {
            (spread == s3 || spread == s5).then_some(StoredImage {
                key: (1, 1, 700),
                columns: 2,
            })
        };
        let near = |i: usize| (f64::from(u32::try_from(i).unwrap_or(0)) - 3.0).abs();
        // Nada está à vista ainda: sobe a de fora (índice 3).
        let first = cols.frame(&|_: usize, _: usize, _: usize| false, &near, &stored);
        assert_eq!(
            first,
            ColumnStep::Upload(PendingColumn {
                spread: order[3],
                column: 0,
                offscreen: true
            }),
            "sem nada à vista, a de fora sobe antes de aparecer"
        );
        // Agora a 3 continua fora e a 5 entrou na vista: o envio de fora é devolvido e o da 5 sobe.
        let second = cols.frame(&|i: usize, _: usize, _: usize| i == 5, &near, &stored);
        assert_eq!(
            second,
            ColumnStep::Swap {
                returned: PendingColumn {
                    spread: order[3],
                    column: 0,
                    offscreen: true
                },
                uploaded: PendingColumn {
                    spread: order[5],
                    column: 0,
                    offscreen: false
                },
            },
            "a de fora é devolvida e a que está à vista sobe"
        );
    }

    #[test]
    fn a2_b9_o_envio_so_conta_quando_sai_num_quadro() {
        let order = ids(20);
        let mut cols = RollColumns::new();
        cols.sync((2..=8, 3..=7), &order);
        let seen = |_: usize, _: usize, _: usize| false;
        let near = |i: usize| (f64::from(u32::try_from(i).unwrap_or(0)) - 5.0).abs();
        // O primeiro quadro escolhe uma coluna; o segundo não a viu, então nada mais sobe.
        let first = cols.frame(&seen, &near, &stored_at(&order, 5));
        assert!(
            matches!(first, ColumnStep::Upload(_)),
            "a primeira coluna é escolhida"
        );
        let second = cols.frame(&seen, &near, &stored_at(&order, 5));
        assert_eq!(
            second,
            ColumnStep::Wait,
            "o envio pendente segura a porta até sair num quadro"
        );
    }

    #[test]
    fn a2_b10_a_coluna_mais_perto_do_centro_sobe_primeiro() {
        let order = ids(20);
        let mut cols = RollColumns::new();
        cols.sync((2..=8, 3..=7), &order);
        // Duas lâminas à vista com imagem: a mais perto do centro (5) sobe antes da 7.
        let stored = |spread: SpreadId| {
            if spread == order[5] || spread == order[7] {
                Some(StoredImage {
                    key: (1, 1, 350),
                    columns: 1,
                })
            } else {
                None
            }
        };
        let seen = |_: usize, _: usize, _: usize| true;
        let near = |i: usize| (f64::from(u32::try_from(i).unwrap_or(0)) - 5.0).abs();
        let first = cols.frame(&seen, &near, &stored);
        assert_eq!(
            first,
            ColumnStep::Upload(PendingColumn {
                spread: order[5],
                column: 0,
                offscreen: false
            })
        );
    }

    #[test]
    fn a2_b11_a_margem_de_retencao_nao_sai_do_album_nas_pontas() {
        // Álbum de 3 lâminas com a primeira à vista: o intervalo começa em 0, não em −2.
        assert_eq!(keep_range(&(0..=0)), 0..=2);
        // A última: o fim passa do total, mas quem usa corta pelo total (o intervalo é aberto no fim).
        assert_eq!(keep_range(&(2..=2)), 0..=4);
        // No meio: a margem dos dois lados.
        assert_eq!(keep_range(&(4..=6)), 2..=8);
    }
}
