//! Cenários da spec A2 (mover a lógica de negócio do binário): a conta que sai do `lamina-app`
//! para o editor dá a mesma resposta. B1–B4: a lista do painel de modelos (bloco 1) e a união de
//! retângulos (bloco 2).

use lamina_core::RelRect;
use lamina_layout::{ModelSlot, SpreadModel};

use crate::Editor;
use crate::models::ModelsStore;

/// Um modelo com `slots` quadros de foto, todos com o mesmo retângulo (a conta olha a quantidade
/// e o nome, não a posição).
fn model(name: &str, slots: usize) -> SpreadModel {
    SpreadModel {
        name: name.to_owned(),
        slots: (0..slots)
            .map(|_| ModelSlot {
                rect: RelRect::new(0.0, 0.0, 0.5, 1.0).unwrap(),
                orientation: None,
                border: Default::default(),
                radius: Default::default(),
            })
            .collect(),
        texts: Vec::new(),
        left: true,
        right: true,
        factory: false,
    }
}

/// Editor com os modelos dados. A biblioteca de fábrica vem sempre junto (é gerada uma vez por
/// processo), então as contas abaixo olham só os modelos do fotógrafo (`factory: false`).
fn editor_with(models: Vec<SpreadModel>) -> Editor {
    let mut store = ModelsStore::default();
    for m in models {
        store.save(m).unwrap();
    }
    let mut editor = Editor::with_prefs(crate::prefs_store::PrefsStore::default());
    editor.set_models(store);
    editor
}

/// Só os modelos do fotógrafo, na ordem em que a lista os traz.
fn mine(editor: &Editor, search: &str) -> Vec<String> {
    crate::model_rows(editor, search)
        .into_iter()
        .filter(|r| !r.factory)
        .map(|r| r.name)
        .collect()
}

#[test]
fn a2_b1_a_busca_filtra_os_modelos() {
    let editor = editor_with(vec![model("Retrato", 1), model("Paisagem", 1)]);
    assert_eq!(
        mine(&editor, "retr"),
        ["Retrato"],
        "só o que casa com a busca"
    );
    // Sem busca, os dois aparecem.
    assert_eq!(
        mine(&editor, ""),
        ["Paisagem", "Retrato"],
        "ordem alfabética dentro do grupo"
    );
}

#[test]
fn a2_b2_os_modelos_agrupam_pela_quantidade_de_fotos() {
    let editor = editor_with(vec![model("Um", 1), model("Dois", 2), model("Outro", 2)]);
    // Os meus vêm antes dos de fábrica; o rótulo aparece uma vez por quantidade.
    let rows = crate::model_rows(&editor, "");
    let mine: Vec<_> = rows.iter().filter(|r| !r.factory).collect();
    let titles: Vec<&str> = mine
        .iter()
        .map(|r| r.group_title.as_str())
        .filter(|t| !t.is_empty())
        .collect();
    assert_eq!(titles, ["1 foto", "2 fotos"], "um rótulo por quantidade");
    // A segunda do grupo de 2 não repete o rótulo.
    assert_eq!(mine[2].group_title, "", "as demais do grupo vêm sem rótulo");
}

#[test]
fn a2_b3_a_ordem_e_quantidade_crescente_e_depois_nome() {
    // "Zebra" com 1 foto vem antes de "Abelha" com 2; dentro do grupo vale o nome.
    let editor = editor_with(vec![
        model("Zebra", 1),
        model("Abelha", 2),
        model("Avestruz", 2),
    ]);
    assert_eq!(
        mine(&editor, ""),
        ["Zebra", "Abelha", "Avestruz"],
        "quantidade crescente, depois nome"
    );
}

#[test]
fn a2_b4_a_uniao_envolve_o_grupo_de_quadros() {
    use crate::PxRect;
    // Dois retângulos que não se tocam: a caixa vai de (10, 20) até (70, 90).
    let a = PxRect {
        x: 10.0,
        y: 20.0,
        width: 20.0,
        height: 30.0,
    };
    let b = PxRect {
        x: 50.0,
        y: 60.0,
        width: 20.0,
        height: 30.0,
    };
    assert_eq!(
        crate::union_all(&[a, b]),
        PxRect {
            x: 10.0,
            y: 20.0,
            width: 60.0,
            height: 70.0,
        }
    );
    // Um só sai igual; sem nenhum, o retângulo padrão.
    assert_eq!(crate::union_all(&[a]), a);
    assert_eq!(crate::union_all(&[]), PxRect::default());
}

#[test]
fn a2_b5_as_linhas_da_sequencia_levam_a_posicao_junto_da_lamina() {
    use crate::motion::{TimelineKey, timeline_rows, with_position};
    // Duas lâminas com fotos nas duas: a linha do tempo traz as fotos e o corte entre elas.
    let project = super::tl_common::built(
        super::tl_common::spec(30.0, 20.0),
        &[
            super::tl_common::H,
            super::tl_common::H,
            super::tl_common::V,
        ],
        2,
    );
    let rows = timeline_rows(&project);
    assert!(
        rows.iter().any(|(k, _)| matches!(k, TimelineKey::Cut(_))),
        "o corte entre as lâminas está na lista"
    );
    let placed = with_position(rows);
    // Cada linha sai com (lâmina, posição): a lâmina é a das linhas de entrada e a posição é a
    // ordem na lista — é o que deixa a janela regravar só quem andou (spec SQ).
    let want: Vec<(usize, usize)> = timeline_rows(&project)
        .iter()
        .enumerate()
        .map(|(i, (_, spread))| (*spread, i))
        .collect();
    let got: Vec<(usize, usize)> = placed.iter().map(|(_, p)| *p).collect();
    assert_eq!(got, want, "a posição de cada linha vem com ela");
    assert_eq!(placed.len(), got.len(), "nenhuma linha se perde");
}
