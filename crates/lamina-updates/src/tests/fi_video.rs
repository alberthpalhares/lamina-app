use std::path::Path;

use crate::news::video_address;

/// Cada endereço `http` ou `https` do texto.
fn addresses(text: &str) -> Vec<&str> {
    text.match_indices("http")
        .map(|(at, _)| {
            let rest = &text[at..];
            let end = rest.find(['"', '\'', ' ', '<', '>']).unwrap_or(rest.len());
            &rest[..end]
        })
        .collect()
}

#[test]
fn fi_b13_a_pagina_do_video_nao_esta_quebrada() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/v");
    let pages: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert!(!pages.is_empty(), "nenhuma página em site/v");
    for page in pages {
        let name = page.file_name().unwrap().to_str().unwrap();
        let address = format!("https://alberthpalhares.github.io/lamina-app/v/{name}");
        assert!(
            video_address(&address).is_some(),
            "nome fora do formato: {name}"
        );
        let text = std::fs::read_to_string(&page).unwrap();
        assert!(text.contains("<title>"), "{name} sem título");
        assert!(
            text.contains(r#"href="../""#),
            "{name} sem o link de volta ao site"
        );
        for address in addresses(&text) {
            let youtube = address.starts_with("https://www.youtube.com/")
                || address.starts_with("https://youtu.be/");
            let site = address.starts_with("https://alberthpalhares.github.io/lamina-app/");
            assert!(youtube || site, "{name}: destino estranho: {address}");
        }
    }
}

#[test]
fn fi_b13_o_endereco_de_fora_reprova_na_conferencia() {
    let text = r#"<a href="http://x.org/a">x</a> <meta content="0;url=https://youtu.be/abc">"#;
    assert_eq!(
        addresses(text),
        vec!["http://x.org/a", "https://youtu.be/abc"]
    );
}
