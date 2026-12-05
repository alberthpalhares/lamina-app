//! O que fazer depois da pergunta "Salvar as alterações?" (spec A2, bloco 6): o passo seguinte
//! que a janela guarda enquanto o fotógrafo responde. Puro — a janela executa.

/// O que fazer depois da resposta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    Close,
    Open,
    NewAlbum,
    /// O início rápido: o álbum vazio com o tamanho padrão, sem assistente (spec IQ).
    QuickStart,
    /// "Reiniciar e atualizar" (spec DS, regra 5).
    Update,
    /// O álbum de exemplo (spec PC, regra 4).
    Example,
    /// Fechar o álbum e voltar à tela inicial; abrir o recente da posição dada (spec TI).
    CloseAlbum,
    OpenRecent(usize),
    /// O álbum que o sistema entregou (duplo clique; spec MA, regra 4).
    OpenReceived,
}
