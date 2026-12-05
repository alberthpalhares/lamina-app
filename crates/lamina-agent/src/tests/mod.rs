mod br_mais;
mod br_support;
mod ca;
mod ca_aberta;
mod common;
mod fs;
mod ia_common;
mod ia_edit;
mod ia_files;
mod ia_models;
mod ia_read;
mod ia_relato;
mod ia_style;
mod iq;
mod md;
mod ml_ia;
mod op;
mod pb;
mod tl_common;
mod tr_support;

#[test]
fn ag_b1_preserva_catalogo_mcp() {
    let tools = crate::tools();
    assert!(!tools.is_empty());
    assert_eq!(tools[0].name, "abrir_album");
    assert_eq!(
        tools.last().map(|tool| tool.name),
        Some("reencontrar_fotos")
    );
    assert!(
        tools
            .iter()
            .all(|tool| tool.schema.get("type") == Some(&serde_json::json!("object")))
    );
}

#[test]
fn ag_b3_recusa_caminho_fora_da_raiz() {
    use serde_json::json;

    use crate::agent::{Agent, AgentOptions, ToolCall, ToolError};

    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("album.lamina");
    let mut agent = Agent::new(AgentOptions {
        roots: Vec::new(),
        images: true,
        cache: lamina_editor::Cache::new(dir.path().join("cache")),
        presets: lamina_editor::builtin_presets(),
    });
    let call = ToolCall::parse("abrir_album", json!({ "caminho": outside })).unwrap();
    let error = agent
        .run(&mut lamina_editor::Editor::new(), call, &|_, _| {})
        .unwrap_err();
    assert!(matches!(error, ToolError::NotAllowed(_)));
    assert!(
        !outside.exists(),
        "a ferramenta não criou nem abriu o arquivo"
    );
}

#[test]
fn ag_b2_edicao_e_desfazivel() {
    use serde_json::json;

    use self::common::Base;
    use self::ia_common::Lab;

    let base = Base::with_photos(30, (600, 400));
    let (mut lab, _) = Lab::opened(&base, false);
    let before = lab.project().clone();
    lab.ok("espelhar", json!({ "lamina": 1 }));
    assert!(lab.labels().last().unwrap().starts_with("IA: Espelhar"));
    lab.ok("desfazer", json!({}));
    assert_eq!(lab.project(), &before);
}

#[test]
fn ag_b4_sem_imagens_na_resposta() {
    use serde_json::json;

    use self::common::Base;
    use self::ia_common::Lab;

    let base = Base::with_photos(30, (600, 400));
    let (mut with_images, _) = Lab::opened(&base, true);
    let expected = with_images.ok("ver_lamina", json!({ "lamina": 1 }));
    assert!(!expected.images.is_empty());
    let (mut lab, _) = Lab::opened(&base, false);
    let reply = lab.ok("ver_lamina", json!({ "lamina": 1 }));
    assert!(reply.images.is_empty());
    assert_eq!(reply.data, expected.data);
}

#[test]
fn rf_b11_a_ia_usa_a_mesma_procura() {
    use serde_json::json;

    use self::common::Base;
    use self::ia_common::Lab;

    let base = Base::with_photos(30, (300, 200));
    let file = base.save(self::ia_common::album_project(&base), "album.lamina");
    let new = base.path("ssd/Casamento");
    std::fs::create_dir_all(&new).unwrap();
    for i in 0..30 {
        std::fs::rename(
            base.path(&format!("fotos/f{i:02}.jpg")),
            new.join(format!("f{i:02}.jpg")),
        )
        .unwrap();
    }
    let mut lab = Lab::new(&base, vec![base.dir.path().to_path_buf()], false);
    lab.ok("abrir_album", json!({ "caminho": file }));
    let reply = lab.ok(
        "reencontrar_fotos",
        json!({ "pasta": new.display().to_string() }),
    );
    assert_eq!(reply.data["reencontradas"], 30);
}
