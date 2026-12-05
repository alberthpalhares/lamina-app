//! Disponibilidade do comando "Experimente agora" nas notas.

use lamina_editor::{Command, Editor};

use crate::news::{NewsItem, NewsSystem, TryNow};

/// Avalia se a novidade pode ser experimentada nesta sessão do editor.
pub fn try_now(editor: &Editor, item: &NewsItem) -> TryNow {
    let here = item
        .only
        .is_none_or(|system| system == NewsSystem::current());
    let command = item.command.as_deref().and_then(Command::from_name);
    let Some(command) = command.filter(|_| here) else {
        return TryNow::Hidden;
    };
    if editor.available(command) {
        TryNow::Ready
    } else if editor.session().is_none() {
        TryNow::Unavailable("Abra um álbum para experimentar.".to_owned())
    } else {
        TryNow::Unavailable("Não dá para experimentar agora.".to_owned())
    }
}
