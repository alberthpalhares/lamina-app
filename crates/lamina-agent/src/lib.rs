//! Domínio das ferramentas de IA do Lamina (spec IA; ADR 0010).
//! O editor fornece operações do álbum; o `lamina-mcp` traduz o protocolo.

pub mod agent;

pub use agent::*;

#[cfg(test)]
mod tests;

// Compatibilidade só para cenários migrados do teste do editor; não expõe APIs novas em produção.
#[cfg(test)]
pub use lamina_editor::*;
