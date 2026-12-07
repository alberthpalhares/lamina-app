//! Instrumentos opcionais de coleta da base de desempenho P0.

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use slint::{Timer, TimerMode};

use crate::Shared;
use crate::state::Pending;

static STARTED: OnceLock<Instant> = OnceLock::new();
static METRICS_ENABLED: OnceLock<bool> = OnceLock::new();

thread_local! {
    static WINDOW_READY: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Inicia o cronômetro do comando oculto de verificação.
pub(super) fn mark_started() {
    let _ = STARTED.set(Instant::now());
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
            ready.duration_since(*started).as_secs_f64() * 1_000.0
        ));
    }
}

/// Ativa as métricas somente quando o coletor P0 as solicita.
fn metrics_enabled() -> bool {
    *METRICS_ENABLED
        .get_or_init(|| metrics_enabled_from(std::env::var("LAMINA_P0_METRICS").ok().as_deref()))
}

fn metrics_enabled_from(value: Option<&str>) -> bool {
    value == Some("1")
}

/// Grava um marco correlacionável sem incluir caminhos ou nomes de fotos.
pub(super) fn memory_mark(mark: &str, fields: &str) {
    if !metrics_enabled() {
        return;
    }
    let elapsed = STARTED
        .get()
        .map(|started| started.elapsed().as_millis())
        .unwrap_or_default();
    super::note(&memory_line(std::process::id(), elapsed, mark, fields));
}

pub(super) fn memory_metrics_enabled() -> bool {
    metrics_enabled()
}

/// Prepara imagens como antes, protegendo o trabalhador e marcando duração/resultado.
pub(super) fn prepare_images(project: &lamina_core::Project, cache: &lamina_editor::Cache) {
    let total = project.photos.len();
    memory_mark("prepare_images_started", &format!("photos={total}"));
    let started = Instant::now();
    let result = lamina_editor::guarded(|| lamina_editor::prepare_images(project, 0, cache));
    match result {
        Ok(failed) => memory_mark(
            "prepare_images_finished",
            &format!(
                "photos={total} failed={failed} duration_ms={}",
                started.elapsed().as_millis()
            ),
        ),
        Err(_) => memory_mark(
            "prepare_images_finished",
            &format!(
                "photos={total} error=1 duration_ms={}",
                started.elapsed().as_millis()
            ),
        ),
    }
}

fn memory_line(pid: u32, elapsed_ms: u128, mark: &str, fields: &str) -> String {
    format!("P0_MEMORY pid={pid} elapsed_ms={elapsed_ms} mark={mark} {fields}")
}

pub(super) fn progress_steps(total: usize, resolved: usize, emitted: u8) -> (u8, Vec<u8>) {
    let reached = if total == 0 {
        4
    } else {
        let numerator = u128::from(u64::try_from(resolved.min(total)).unwrap_or(u64::MAX)) * 4;
        let denominator = u128::from(u64::try_from(total).unwrap_or(u64::MAX));
        let steps = numerator
            .checked_div(denominator)
            .unwrap_or_default()
            .min(4);
        u8::try_from(steps).unwrap_or(4)
    };
    let next = reached.max(emitted);
    (next, ((emitted + 1)..=next).map(|step| step * 25).collect())
}

pub(super) fn append_report_line(path: &std::path::Path, line: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(format!("{line}\n").as_bytes())
}

/// Mantém o temporizador da coleta P0 enquanto o relatório de verificação está aberto.
pub(super) fn request_timer(app: &Shared, check: &super::Check) -> Option<Timer> {
    if check.changed || check.file.is_some() {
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use lamina_core::{AlbumSpec, Dpi, Mm, Project};
    use lamina_editor::Cache;

    use super::*;

    #[test]
    fn mm_b1_metricas_de_memoria_sao_opt_in() {
        assert!(!metrics_enabled_from(None));
        assert!(!metrics_enabled_from(Some("0")));
        assert!(metrics_enabled_from(Some("1")));
    }

    #[test]
    fn mm_b2_marco_tem_pid_tempo_e_contagens() {
        assert_eq!(
            memory_line(
                42,
                17,
                "album_thumbs_requested",
                "requested=1000 pending=1000"
            ),
            "P0_MEMORY pid=42 elapsed_ms=17 mark=album_thumbs_requested requested=1000 pending=1000"
        );
    }

    #[test]
    fn mm_b3_progresso_emite_cada_quarto_uma_so_vez() {
        assert_eq!(progress_steps(100, 25, 0), (1, vec![25]));
        assert_eq!(progress_steps(100, 25, 1), (1, vec![]));
        assert_eq!(progress_steps(100, 100, 1), (4, vec![50, 75, 100]));
        assert_eq!(progress_steps(0, 0, 0), (4, vec![25, 50, 75, 100]));
    }

    #[test]
    fn mm_b4_coleta_nao_muda_os_arquivos_derivados() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("foto.jpg");
        image::RgbImage::new(32, 24).save(&source).unwrap();
        let spec =
            AlbumSpec::new(Mm::from_cm(30.0), Mm::from_cm(30.0), Dpi::new(300).unwrap()).unwrap();
        let mut project = Project::new("medição", spec);
        let id = project.add_photo(&source, 32, 24);
        project.photos.last_mut().unwrap().fingerprint = Some("mm-fixture".to_owned());
        let photo = project.photo(id).unwrap().clone();
        let plain = Cache::new(dir.path().join("plain"));
        let traced = Cache::new(dir.path().join("traced"));

        assert_eq!(prepare_images_traced(&project, &plain, |_, _| {}), 0);
        let mut marks = Vec::new();
        assert_eq!(
            prepare_images_traced(&project, &traced, |mark, fields| {
                marks.push(memory_line(7, 3, mark, fields));
            }),
            0
        );
        assert_eq!(marks.len(), 2);
        assert_eq!(
            derived_bytes(&plain, &photo),
            derived_bytes(&traced, &photo)
        );
    }

    #[test]
    fn mm_b5_relatorio_sem_permissao_nao_panic() {
        let dir = tempfile::tempdir().unwrap();
        let result = append_report_to(dir.path(), "P0_MEMORY mark=teste");
        assert!(matches!(
            result,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::IsADirectory
                )
        ));
    }

    fn derived_bytes(cache: &Cache, photo: &lamina_core::Photo) -> (Vec<u8>, Vec<u8>) {
        let thumb = std::fs::read(cache.thumbnail(photo).unwrap()).unwrap();
        let screen = std::fs::read(cache.screen(photo).unwrap()).unwrap();
        (thumb, screen)
    }

    fn append_report_to(path: &Path, line: &str) -> std::io::Result<()> {
        append_report_line(path, line)
    }

    fn prepare_images_traced(
        project: &Project,
        cache: &Cache,
        mut mark: impl FnMut(&str, &str),
    ) -> usize {
        let total = project.photos.len();
        mark("prepare_images_started", &format!("photos={total}"));
        let started = Instant::now();
        let failed = lamina_editor::prepare_images(project, 0, cache);
        mark(
            "prepare_images_finished",
            &format!(
                "photos={total} failed={failed} duration_ms={}",
                started.elapsed().as_millis()
            ),
        );
        failed
    }
}

