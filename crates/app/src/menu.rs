//! Actions, keyboard shortcuts and the menu structure shared by the native
//! menu bar (macOS) and the in-window one (Linux, Windows).
use gpui::{Action, App, KeyBinding, Menu, MenuItem, actions};
use senalero_core::i18n::{ES, parse_po};
use std::collections::HashMap;

/// Marks a string for translation where it is translated later.
pub const fn tk(s: &'static str) -> &'static str {
    s
}

#[derive(Clone)]
pub struct Lang {
    pub spanish: bool,
    catalog: HashMap<String, String>,
}

impl Lang {
    pub fn new(spanish: bool) -> Self {
        Lang { spanish, catalog: parse_po(ES) }
    }

    pub fn from_env() -> Self {
        let var = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty()))
            .unwrap_or_default();
        Self::new(var.starts_with("es"))
    }

    pub fn t(&self, s: &'static str) -> String {
        match self.catalog.get(s) {
            Some(es) if self.spanish => es.clone(),
            _ => s.into(),
        }
    }
}

actions!(
    senalero,
    [
        NewDocument, Open, Save, SaveAs, ExportSvg, ExportDwg, Quit, Undo, Redo, DuplicateBoard,
        DeleteBoard, MoveUp, MoveDown, AddDestination, AddGantry, AddAdvanceGantry, AddDecisionGantry, AddStreet, AddPreventive, AddService,
        AddTourist, ZoomIn, ZoomOut, ZoomActual, ZoomFit, ToggleGrid, ToggleSidebar,
        ToggleLanguage, Help, Cancel,
    ]
);

pub type Entry = Option<(&'static str, Box<dyn Action>, &'static str)>;

fn e(label: &'static str, action: impl Action, key: &'static str) -> Entry {
    Some((label, Box::new(action), key))
}

/// (menu title, entries); `None` is a separator.
pub fn menus() -> Vec<(&'static str, Vec<Entry>)> {
    vec![
        (tk("File"), vec![
            e(tk("New Document"), NewDocument, "secondary-n"),
            e(tk("Open…"), Open, "secondary-o"),
            None,
            e(tk("Save"), Save, "secondary-s"),
            e(tk("Save As…"), SaveAs, "secondary-shift-s"),
            None,
            e(tk("Export as SVG…"), ExportSvg, "secondary-e"),
            e(tk("Export as DWG…"), ExportDwg, "secondary-shift-e"),
            None,
            e(tk("Quit Señalero"), Quit, "secondary-q"),
        ]),
        (tk("Edit"), vec![
            e(tk("Undo"), Undo, "secondary-z"),
            e(tk("Redo"), Redo, "secondary-shift-z"),
            None,
            e(tk("Duplicate Board"), DuplicateBoard, "secondary-d"),
            e(tk("Delete Board"), DeleteBoard, "secondary-backspace"),
            e(tk("Move Board Up"), MoveUp, "alt-up"),
            e(tk("Move Board Down"), MoveDown, "alt-down"),
        ]),
        (tk("Insert"), vec![
            e(tk("Destination Board"), AddDestination, "alt-1"),
            e(tk("Street Name Sign"), AddStreet, "alt-2"),
            e(tk("Warning Sign"), AddPreventive, "alt-3"),
            e(tk("Service Sign"), AddService, "alt-4"),
            e(tk("Tourist Sign"), AddTourist, "alt-5"),
            None,
            e(tk("Advance Gantry Sign"), AddAdvanceGantry, "alt-6"),
            e(tk("Decision Gantry Sign"), AddDecisionGantry, "alt-7"),
        ]),
        (tk("View"), vec![
            e(tk("Zoom In"), ZoomIn, "secondary-="),
            e(tk("Zoom Out"), ZoomOut, "secondary--"),
            e(tk("Zoom to 100%"), ZoomActual, "secondary-0"),
            e(tk("Zoom to Fit"), ZoomFit, "secondary-9"),
            None,
            e(tk("Show Grid"), ToggleGrid, "secondary-'"),
            e(tk("Show Sidebar"), ToggleSidebar, "f9"),
            e(tk("Switch Language"), ToggleLanguage, "secondary-shift-l"),
        ]),
        (tk("Help"), vec![e(tk("Señalero Help"), Help, "f1")]),
    ]
}

/// "secondary" is Command on macOS and Control elsewhere.
pub fn keys(key: &str) -> String {
    key.replace("secondary", if cfg!(target_os = "macos") { "cmd" } else { "ctrl" })
}

pub fn bind_keys(cx: &mut App) {
    let mut bindings = vec![KeyBinding::new("escape", Cancel, None)];
    for (_, entries) in menus() {
        for (_, action, key) in entries.into_iter().flatten() {
            bindings.push(KeyBinding::load(&self::keys(key), action, None, false, None, cx).expect("valid shortcut"));
        }
    }
    cx.bind_keys(bindings);
}

/// Human-readable shortcut for the current platform.
pub fn shortcut(key: &str) -> String {
    let mac = cfg!(target_os = "macos");
    key.replace("secondary-", if mac { "⌘" } else { "Ctrl+" })
        .replace("shift-", if mac { "⇧" } else { "Shift+" })
        .replace("alt-", if mac { "⌥" } else { "Alt+" })
        .to_uppercase()
        .replace("CTRL+", "Ctrl+")
        .replace("SHIFT+", "Shift+")
        .replace("ALT+", "Alt+")
}

pub fn set_native(lang: &Lang, cx: &mut App) {
    cx.set_menus(menus().into_iter().map(|(title, entries)| {
        Menu::new(lang.t(title)).items(entries.into_iter().map(|entry| match entry {
            Some((label, action, _)) => MenuItem::Action {
                name: lang.t(label).into(),
                action,
                os_action: None,
                checked: false,
                disabled: false,
            },
            None => MenuItem::separator(),
        }))
    }));
}
