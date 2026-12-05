//! `lamina-updates`: domínio de atualizações automáticas, notas de versão e novidades.

#[cfg(test)]
mod tests;
mod try_now;
pub mod updates;

pub use try_now::try_now;
pub use updates::association;
pub use updates::news;
pub use updates::{
    CHECK_FAILED, Channel, Job, NOT_INSTALLED, Outcome, Phase, Step, UPDATES_FILE,
    UPDATES_UNREADABLE, UpdateError, UpdatePrefs, Updater, Updates, UpdatesStore, Version,
    download_failed, restart_args, run,
};
