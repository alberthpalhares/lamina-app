use super::*;
use lamina_core::testing::HEAVY_TRIES;
use lamina_core::{AlbumSpec, Dpi, FrameContent, Mm, Project, RelRect, Rgb, TextBox};

fn p0_text_album() -> Project {
    let size = Mm::from_cm(30.0);
    let dpi = Dpi::new(300).unwrap();
    let spec = AlbumSpec::new(size, size, dpi).unwrap();
    let mut project = Project::new("Medição P0 de texto", spec);
    let rect = RelRect::new(0.1, 0.2, 0.8, 0.6).unwrap();
    for index in 0..20 {
        let spread = project.add_spread();
        let mut text = TextBox::new(Rgb::BLACK);
        text.text = format!("Texto base {index:02}");
        project
            .add_frame(spread, rect, FrameContent::Text(text))
            .unwrap();
    }
    project
}

/// Coleta manual P0-B3: eventos de tecla passam pelo TextEdit e pelo callback de edição do app.
#[test]
#[ignore = "coleta P0 em três rodadas; desenho de teste Slint, não backend nativo"]
fn p0_b3_mede_latencia_de_tecla_em_20_quadros_texto_rapido() {
    on_film_thread(|| {
        for round in 1..=HEAVY_TRIES {
            let dir = tempfile::tempdir().unwrap();
            let script = with_steps("vazio", "");
            let mut film = Film::for_test(&script, dir.path());
            {
                let mut app = film.app().borrow_mut();
                app.editor.adopt(p0_text_album());
                app.project_changed();
                app.refresh_all();
            }
            film.settle_layout();

            for spread in 0..20 {
                {
                    let mut app = film.app().borrow_mut();
                    if spread > 0 {
                        assert!(app.editor.run(Command::NextSpread));
                    }
                    app.editor.select_frame(Some(0));
                    assert!(app.editor.run(Command::EditText));
                    app.refresh_current();
                }
                film.stage.frame(|| {});
                let before = film
                    .app()
                    .borrow()
                    .editor
                    .selected_text()
                    .unwrap()
                    .text
                    .clone();
                let window = film.window().window();
                let started = Instant::now();
                film.stage.frame(|| {
                    window.dispatch_event(slint::platform::WindowEvent::KeyPressed {
                        text: "x".into(),
                    });
                    window.dispatch_event(slint::platform::WindowEvent::KeyReleased {
                        text: "x".into(),
                    });
                });
                let elapsed = started.elapsed();
                let elapsed_ms = elapsed.as_secs_f64() * 1_000.0;
                let after = film
                    .app()
                    .borrow()
                    .editor
                    .selected_text()
                    .unwrap()
                    .text
                    .clone();
                assert_ne!(before, after, "a tecla não editou o quadro {spread}");
                assert!(elapsed <= budget(50), "evento de tecla levou {elapsed:?}");
                eprintln!("P0-B3 rodada={round} quadro={spread:02} latencia_ms={elapsed_ms:.3}");
            }
        }
    });
}
