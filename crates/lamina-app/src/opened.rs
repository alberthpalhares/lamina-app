//! Os arquivos que o sistema entrega ao Lamina (spec MA): o duplo clique, o "Abrir com", o ícone
//! do Dock e o `lamina-app <arquivo>`. A decisão é do `lamina_editor::received`; aqui só executa.
//!
//! No Windows e no Linux o arquivo chega como argumento. No Mac chega pelo evento "abrir
//! documentos", que o `fmv-macos-events` recebe (ADR 0013); um temporizador esvazia a caixa dele
//! quando o estado está livre. O evento "sair" do Mac segue o caminho de fechar a janela.

mod p0;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use lamina_editor::received::Received;
use slint::Timer;

use crate::Shared;
use crate::files;
use crate::state::{App, Pending};

static REPORT: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

thread_local! {
    /// O relatório já foi escrito (o tempo limite não escreve por cima).
    static REPORTED: Cell<bool> = const { Cell::new(false) };
}

/// Quanto a verificação escondida espera por um arquivo (regra 10).
const WAIT_FOR: Duration = Duration::from_secs(30);

/// `lamina-app --verificar-abertura <relatório> [--com-alteracoes] [álbum]` (regra 10): o
/// relatório, se começa com um álbum alterado e, fora do Mac, o álbum que faz as vezes do duplo
/// clique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub report: PathBuf,
    pub changed: bool,
    pub file: Option<PathBuf>,
}

/// A opção da verificação que começa com um álbum novo, não salvo (spec MA, MA-B6).
const CHANGED: &str = "--com-alteracoes";

/// A verificação escondida, se é essa a chamada. Sem o relatório, sai com 1 sem janela.
pub fn requested() -> Option<Check> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != "--verificar-abertura" {
        return None;
    }
    p0::mark_started();
    let Some(report) = args.next() else {
        eprintln!("--verificar-abertura: falta o arquivo do relatório");
        std::process::exit(1);
    };
    let mut next = args.next();
    let changed = next.as_ref().is_some_and(|a| a == CHANGED);
    if changed {
        next = args.next();
    }
    Some(Check {
        report: PathBuf::from(report),
        changed,
        file: next.map(PathBuf::from),
    })
}

/// Marca a janela e o editor prontos, antes de entregar o arquivo ao fluxo normal de abertura.
pub fn mark_window_ready() {
    p0::mark_window_ready();
}

/// Instrumenta o pedido de preparação das imagens para a coleta B4 opt-in.
pub(crate) fn memory_mark(mark: &str, fields: &str) {
    p0::memory_mark(mark, fields);
}

pub(crate) fn memory_metrics_enabled() -> bool {
    p0::memory_metrics_enabled()
}

pub(crate) fn memory_progress_steps(total: usize, resolved: usize, emitted: u8) -> (u8, Vec<u8>) {
    p0::progress_steps(total, resolved, emitted)
}

/// Gera imagens em segundo plano, preservando o tratamento de pânico do fluxo normal.
pub(crate) fn prepare_images(project: &lamina_core::Project, cache: &lamina_editor::Cache) {
    p0::prepare_images(project, cache);
}

/// O argumento da linha de comando (Windows, Linux e a volta depois de atualizar). O `-psn_` que
/// o Mac antigo passava não é arquivo.
pub fn from_args(app: &mut App) {
    if let Some(file) = std::env::args_os()
        .nth(1)
        .filter(|a| !a.to_string_lossy().starts_with("-psn_"))
    {
        receive(app, &[PathBuf::from(file)]);
    }
}

/// Executa a decisão do editor para os arquivos recebidos (regras 2 a 4).
pub fn receive(app: &mut App, paths: &[PathBuf]) {
    match app.editor.receive(paths) {
        Received::Open { path, ask, notice } => {
            if ask {
                // O editor guarda o recebido até a resposta (`take_received` em `proceed`).
                files::request(app, Pending::OpenReceived);
                answer_for_check(app);
            } else {
                open(app, &path);
            }
            if let Some(notice) = notice {
                app.notice = notice;
                app.refresh_current();
            }
        }
        Received::AlreadyOpen => {
            if app
                .session()
                .is_some_and(|session| session.file().is_some())
            {
                report_opened(app);
            }
        }
        Received::Ignore { notice } => {
            fail(&format!("erro: {notice}"));
            app.notice = notice;
            app.refresh_current();
        }
    }
}

/// "Salvar as alterações?" respondida com Salvar ou Não salvar: abre o álbum que esperava.
pub fn proceed(app: &mut App) {
    if let Some(path) = app.editor.take_received() {
        open(app, &path);
    }
}

/// Na verificação escondida com alterações: anota a pergunta e responde "Não salvar", pelo
/// mesmo caminho do botão (`files::answer`).
fn answer_for_check(app: &mut App) {
    if report_path().is_none() || app.pending != Some(Pending::OpenReceived) {
        return;
    }
    note("pergunta: Salvar as alterações? → Não salvar");
    files::answer(app, 1);
}

fn open(app: &mut App, path: &Path) {
    files::open_file(app, path);
}

/// Na verificação escondida: o álbum abriu? Grava o relatório e fecha depois de mostrar.
pub(crate) fn report_opened(app: &App) {
    if report_path().is_none() {
        return;
    }
    let Some(session) = app.session() else {
        fail("erro: o álbum não abriu");
        return;
    };
    let Some(path) = session.file() else {
        fail("erro: o álbum não abriu");
        return;
    };
    let count = session.spread_count();
    write(&format!("aberto: {} ({count} lâminas)", path.display()));
    p0::report_album_open_metrics(session.missing_scan_duration());
    let keep_open = std::env::var("LAMINA_P0_KEEP_OPEN").is_ok_and(|value| value == "1");
    if !keep_open {
        Timer::single_shot(crate::verify::SHOW_FOR, || {
            // Fechando: um erro aqui só deixa a janela aberta até o tempo limite do CI.
            let _ = slint::quit_event_loop();
        });
    }
}

/// Registra a falha no modo de verificação, depois que a tentativa assíncrona terminou.
pub(crate) fn report_failed() {
    fail("erro: o álbum não abriu");
}

/// Na verificação escondida, se nada foi relatado ainda: grava o motivo e sai com 1.
fn fail(line: &str) {
    if report_path().is_some() && !REPORTED.get() {
        write(line);
        std::process::exit(1);
    }
}

/// A última linha do relatório: depois dela, o tempo limite não escreve mais nada.
fn write(line: &str) {
    REPORTED.set(true);
    note(line);
}

/// Uma linha a mais no relatório.
fn note(line: &str) {
    let Some(report) = report_path() else { return };
    if let Err(e) = p0::append_report_line(&report, line) {
        eprintln!("--verificar-abertura: {}: {e}", report.display());
    }
}

fn report_path() -> Option<PathBuf> {
    REPORT.get()?.lock().ok()?.clone()
}

/// O que precisa viver até a janela fechar: o ouvinte do Mac e o temporizador dele.
pub struct Listener {
    #[cfg(target_os = "macos")]
    _mac: mac::Mac,
    _p0_request: Option<Timer>,
}

/// Começa a ouvir os arquivos do sistema; com a verificação escondida, marca o tempo limite e,
/// fora do Mac, entrega o álbum do argumento.
pub fn listen(app: &Shared, check: Option<Check>) -> Listener {
    let mut p0_request = None;
    if let Some(check) = check {
        *REPORT
            .get_or_init(|| Mutex::new(None))
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(check.report.clone());
        p0::report_window_ready();
        p0_request = p0::request_timer(app, &check);
        if p0_request.is_none() {
            Timer::single_shot(WAIT_FOR, || fail("erro: nenhum arquivo chegou"));
        }
        if check.changed {
            changed_album(&mut app.borrow_mut());
        }
        if let Some(file) = check.file {
            receive(&mut app.borrow_mut(), &[file]);
        }
    }
    Listener {
        #[cfg(target_os = "macos")]
        _mac: mac::Mac::listen(app),
        _p0_request: p0_request,
    }
}

impl std::fmt::Debug for Listener {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Listener")
    }
}

/// Um álbum novo, nunca salvo, como "Começar sem fotos": tem alterações a perguntar.
fn changed_album(app: &mut App) {
    let cm30 = lamina_core::Mm::from_cm(30.0);
    let Ok(dpi) = lamina_core::Dpi::new(300) else {
        return;
    };
    let Ok(spec) = lamina_core::AlbumSpec::new(cm30, cm30, dpi) else {
        return;
    };
    app.editor
        .adopt(lamina_core::Project::new("Álbum com alterações", spec));
    app.project_changed();
}

#[cfg(target_os = "macos")]
mod mac {
    use fmv_macos_events::{Event, Inbox, Registration};
    use slint::{Timer, TimerMode};

    use crate::Shared;
    use crate::state::Pending;

    /// De quanto em quanto tempo a caixa do Mac é esvaziada.
    const STEP: std::time::Duration = std::time::Duration::from_millis(100);

    pub struct Mac {
        _registration: Registration,
        _timer: Timer,
    }

    impl std::fmt::Debug for Mac {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Mac")
        }
    }

    impl Mac {
        /// Registra os tratadores antes de o laço de eventos começar (ADR 0013).
        pub fn listen(app: &Shared) -> Mac {
            let (registration, inbox) = Registration::install();
            let timer = Timer::default();
            let app = app.clone();
            timer.start(TimerMode::Repeated, STEP, move || drain(&app, &inbox));
            Mac {
                _registration: registration,
                _timer: timer,
            }
        }
    }

    fn drain(app: &Shared, inbox: &Inbox) {
        // Com um diálogo de arquivo aberto, o estado está emprestado: o arquivo espera.
        let Ok(mut app) = app.try_borrow_mut() else {
            return;
        };
        for event in inbox.drain() {
            match event {
                Event::Open(paths) => super::receive(&mut app, &paths),
                Event::Quit => crate::files::request(&mut app, Pending::Close),
            }
        }
    }
}

