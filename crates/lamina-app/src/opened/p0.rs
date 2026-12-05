//! Instrumentos opcionais de coleta da base de desempenho P0.

use std::cell::Cell;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use slint::{Timer, TimerMode};

use crate::Shared;
use crate::state::Pending;

thread_local! {
    /// Início do comando de abertura e instante em que a janela ficou pronta para receber o álbum.
    static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
    static WINDOW_READY: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Inicia o cronômetro do comando oculto de verificação.
pub(super) fn mark_started() {
    STARTED.set(Some(Instant::now()));
}

/// Marca a janela pronta para abrir o álbum.
pub(super) fn mark_window_ready() {
    WINDOW_READY.set(Some(Instant::now()));
}

/// Registra os tempos após o álbum abrir; nada é escrito fora da coleta opt-in.
pub(super) fn report_album_open_metrics(missing_scan: Duration) {
    if !metrics_enabled() {
        return;
    }
    if let Some(ready) = WINDOW_READY.get() {
        super::note(&format!(
            "P0_METRIC album_open_ms={:.3}",
            Instant::now().duration_since(ready).as_secs_f64() * 1_000.0
        ));
    }
    super::note(&format!(
        "P0_METRIC missing_scan_ms={:.3}",
        missing_scan.as_secs_f64() * 1_000.0
    ));
}

/// Registra o tempo de inicialização antes de receber o arquivo.
pub(super) fn report_window_ready() {
    if !metrics_enabled() {
        return;
    }
    if let (Some(started), Some(ready)) = (STARTED.get(), WINDOW_READY.get()) {
        super::note(&format!(
            "P0_METRIC window_ready_ms={:.3}",
            ready.duration_since(started).as_secs_f64() * 1_000.0
        ));
    }
}

/// Ativa as métricas somente quando o coletor P0 as solicita.
fn metrics_enabled() -> bool {
    std::env::var("LAMINA_P0_METRICS").is_ok_and(|value| value == "1")
}

/// Mantém o temporizador da coleta P0 enquanto o relatório de verificação está aberto.
pub(super) fn request_timer(app: &Shared, check: &super::Check) -> Option<Timer> {
    if !metrics_enabled() || check.changed || check.file.is_some() {
        return None;
    }
    let request_file = std::env::var_os("LAMINA_P0_REQUEST_FILE").map(PathBuf::from)?;
    Some(poll_requests(app.clone(), request_file))
}

/// Recebe um álbum ou fecha o atual pelo mesmo comando interno da aplicação.
fn poll_requests(app: Shared, request_file: PathBuf) -> Timer {
    let timer = Timer::default();
    let mut handled: Option<String> = None;
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        let Ok(contents) = std::fs::read_to_string(&request_file) else {
            return;
        };
        let request = contents.trim().to_owned();
        if request.is_empty() || handled.as_ref() == Some(&request) {
            return;
        }
        let Ok(mut app) = app.try_borrow_mut() else {
            return;
        };
        if request.eq_ignore_ascii_case("FECHAR") {
            close_album(&mut app);
        } else {
            super::receive(&mut app, &[PathBuf::from(&request)]);
        }
        handled = Some(request);
    });
    timer
}

fn close_album(app: &mut crate::state::App) {
    let had_album = app.session().is_some();
    crate::files::request(app, Pending::CloseAlbum);
    let closed = had_album && app.session().is_none();
    super::note(if closed {
        "P0_METRIC album_closed=1"
    } else {
        "P0_METRIC album_closed=0"
    });
}
