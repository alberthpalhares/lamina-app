//! Diálogo para a decisão de reduzir uma diagramação manual (spec ML, FQ e EG).

use slint::{ComponentHandle, SharedString, VecModel};

use crate::state::App;
use crate::{AppWindow, ManualChangeUi};

pub fn refresh(app: &mut App) {
    let Some(window) = app.window.upgrade() else {
        return;
    };
    let ui = window.global::<ManualChangeUi>();
    let Some(prompt) = app.editor.manual_change_prompt() else {
        ui.set_show(false);
        ui.set_photos(model(Vec::new()));
        ui.set_selected(-1);
        return;
    };
    let photos = app.editor.manual_change_options();
    let selected = ui.get_selected();
    let selected = usize::try_from(selected)
        .ok()
        .filter(|index| *index < photos.len())
        .map_or(if photos.is_empty() { -1 } else { 0 }, |index| {
            i32::try_from(index).unwrap_or(0)
        });
    ui.set_show(true);
    ui.set_title(prompt.title.into());
    ui.set_message(prompt.message.into());
    ui.set_keep_label(prompt.keep_label.into());
    ui.set_replacement_question(prompt.replacement_question.into());
    ui.set_choosing(prompt.choosing_replacement);
    ui.set_can_replace(!photos.is_empty());
    ui.set_photos(model(
        photos
            .into_iter()
            .map(|photo| SharedString::from(photo.name))
            .collect(),
    ));
    ui.set_selected(selected);
}

fn model(items: Vec<SharedString>) -> slint::ModelRc<SharedString> {
    slint::ModelRc::new(VecModel::from(items))
}

fn refresh_after(app: &mut App, changed: bool) {
    if changed {
        app.refresh_all();
    } else {
        app.refresh_current();
    }
}

pub fn connect(window: &AppWindow, app: &std::rc::Rc<std::cell::RefCell<App>>) {
    let ui = window.global::<ManualChangeUi>();
    let shared = app.clone();
    ui.on_update_layout(move || {
        let mut app = shared.borrow_mut();
        let changed = app.editor.update_manual_layout();
        refresh_after(&mut app, changed);
    });
    let shared = app.clone();
    ui.on_keep_layout(move || {
        let mut app = shared.borrow_mut();
        app.editor.begin_manual_replacement();
        app.refresh_current();
    });
    let shared = app.clone();
    ui.on_choose_photo(move || {
        let mut app = shared.borrow_mut();
        let selected = usize::try_from(app.window.upgrade().map_or(-1, |window| {
            window.global::<ManualChangeUi>().get_selected()
        }));
        let id = selected.ok().and_then(|index| {
            app.editor
                .manual_change_options()
                .get(index)
                .map(|photo| photo.id)
        });
        let changed = id.is_some_and(|photo| app.editor.accept_manual_replacement(photo));
        refresh_after(&mut app, changed);
    });
    let shared = app.clone();
    ui.on_cancel(move || {
        let mut app = shared.borrow_mut();
        app.editor.cancel_manual_change();
        app.refresh_current();
    });
    refresh(&mut app.borrow_mut());
}
