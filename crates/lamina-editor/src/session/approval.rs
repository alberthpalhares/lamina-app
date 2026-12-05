//! A sessão na aprovação do cliente (spec AC, seção 3): guarda a pasta de saída por álbum.

use std::path::{Path, PathBuf};

use super::Session;

/// Pasta padrão da primeira geração, ao lado do arquivo do álbum.
const APPROVAL_FOLDER: &str = "aprovacao-cliente";

impl Session {
    /// A última pasta usada neste álbum, nesta sessão; a primeira vez, `aprovacao-cliente` ao lado do
    /// arquivo do álbum (ou das fotos, num álbum ainda sem arquivo).
    pub fn approval_folder(&self) -> PathBuf {
        if let Some(folder) = &self.approval_folder {
            return folder.clone();
        }
        let base = self
            .file
            .as_deref()
            .and_then(Path::parent)
            .or_else(|| self.album().photos.first().and_then(|p| p.path.parent()))
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        base.join(APPROVAL_FOLDER)
    }

    pub fn set_approval_folder(&mut self, folder: &Path) {
        self.approval_folder = Some(folder.to_path_buf());
    }
}
