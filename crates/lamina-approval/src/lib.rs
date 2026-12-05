//! `lamina-approval`: domínio da aprovação do cliente — campos, preferências, conferência e orquestração.
//! O editor fornece sessão/cache; o exportador conserva a composição e a gravação dos arquivos.

mod check;
mod form;
mod generation;
mod messages;
mod store;
#[cfg(test)]
mod tests;

pub use check::{ApprovalCheck, check_approval};
pub use form::{ApprovalForm, ApprovalProblems};
pub use generation::{approval_finished, generate_approval, generate_approval_and_finish};
pub use messages::{approval_progress, approval_replace};
pub use store::{APPROVAL_FILE, ApprovalStore, PhotographerData};
