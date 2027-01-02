//! Main window: menu bar, toolbar, canvas and properties sidebar.
use crate::menu::*;
use crate::text_input::{Changed, TextInput};
use crate::theme::Theme;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, Focusable, Image, ImageFormat,
    PathPromptOptions, PromptLevel, SharedString, Stateful, Subscription, Window, div, img,
    prelude::*, px,
};
use senalero_core::layout::Warning;
use senalero_core::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Pixels per centimetre at 100% zoom.
const BASE: f32 = 3.0;

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Width,
    Height,
    Letter,
    LineText(usize),
    Legend,
    ShieldNumber(usize),
    StreetType,
    Name,
    Neighborhood,
    PostalCode,
    Delegation,
    Area,
    Plate,
}

pub struct Editor {
    lang: Lang,
    doc: Document,
    saved: String,
    path: Option<PathBuf>,
    selected: usize,
    zoom: f32,
    fit: bool,
    grid: bool,
    sidebar: bool,
    help: bool,
    open_menu: Option<usize>,
    undo: Vec<Document>,
    redo: Vec<Document>,
    last_edit: Option<Field>,
    inputs: Vec<(Field, Entity<TextInput>, Subscription)>,
    preview: Option<(String, Arc<Image>)>,
    status: Option<String>,
    focus: FocusHandle,
    theme: Theme,
    _appearance: Subscription,
}

impl Focusable for Editor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Editor {
    pub fn new(lang: Lang, file: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            this.theme = Theme::of(window.appearance());
            for (_, input, _) in &this.inputs {
                input.update(cx, |i, _| i.set_colors(this.theme.text, this.theme.field));
            }
            cx.notify();
        });
        let mut editor = Editor {
            lang,
            doc: Document::default(),
            saved: Document::default().to_json(),
            path: None,
            selected: 0,
            zoom: 1.0,
            fit: true,
            grid: false,
            sidebar: true,
            help: false,
            open_menu: None,
            undo: vec![],
            redo: vec![],
            last_edit: None,
            inputs: vec![],
            preview: None,
            status: None,
            focus: cx.focus_handle(),
            theme: Theme::of(window.appearance()),
            _appearance: appearance,
        };
        if let Some(f) = file {
            editor.load(&f);
        }
        editor.rebuild_inputs(cx);
        editor
    }

    fn dirty(&self) -> bool {
        self.doc.to_json() != self.saved
    }

    fn load(&mut self, path: &Path) {
        match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|s| Document::from_json(&s)) {
            Ok(doc) => {
                self.saved = doc.to_json();
                self.doc = doc;
                self.path = Some(path.into());
                self.selected = 0;
                self.undo.clear();
                self.redo.clear();
                self.status = None;
            }
            Err(e) => self.status = Some(format!("{}: {e}", self.lang.t("Could not open the file"))),
        }
    }

    // ---- editing -----------------------------------------------------------

    /// Records an undo step; consecutive typing in one field is one step.
    fn checkpoint(&mut self, field: Option<Field>) {
        if field.is_none() || field != self.last_edit {
            self.undo.push(self.doc.clone());
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.last_edit = field;
        self.redo.clear();
        self.status = None;
    }

    /// Boards on one gantry share their height and letter height.
    fn sync_gantry(&mut self) {
        let Some(b) = self.doc.boards.get(self.selected) else { return };
        let (height, letter) = (b.height, b.letter);
        for i in self.doc.gantry_row(self.selected) {
            (self.doc.boards[i].height, self.doc.boards[i].letter) = (height, letter);
        }
    }

    fn change(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Board)) {
        if self.selected < self.doc.boards.len() {
            self.checkpoint(None);
            let b = &mut self.doc.boards[self.selected];
            let size = (b.height, b.letter);
            f(b);
            if (b.height, b.letter) != size {
                self.sync_gantry();
            }
            self.rebuild_inputs(cx);
            cx.notify();
        }
    }

    fn add(&mut self, board: Board, cx: &mut Context<Self>) {
        self.checkpoint(None);
        let at = (self.selected + 1).min(self.doc.boards.len());
        self.doc.boards.insert(at, board);
        self.selected = at;
        // A board joining a gantry takes the size of its neighbours.
        if let Some(i) = self.doc.gantry_row(at).find(|&i| i != at) {
            let (height, letter) = (self.doc.boards[i].height, self.doc.boards[i].letter);
            (self.doc.boards[at].height, self.doc.boards[at].letter) = (height, letter);
        }
        self.rebuild_inputs(cx);
        cx.notify();
    }

    fn move_board(&mut self, delta: isize, cx: &mut Context<Self>) {
        let to = self.selected as isize + delta;
        if to >= 0 && (to as usize) < self.doc.boards.len() {
            self.checkpoint(None);
            self.doc.boards.swap(self.selected, to as usize);
            self.selected = to as usize;
            self.rebuild_inputs(cx);
            cx.notify();
        }
    }

    fn step_history(&mut self, back: bool, cx: &mut Context<Self>) {
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        if let Some(doc) = from.pop() {
            to.push(std::mem::replace(&mut self.doc, doc));
            self.selected = self.selected.min(self.doc.boards.len().saturating_sub(1));
            self.last_edit = None;
            self.rebuild_inputs(cx);
            cx.notify();
        }
    }

    fn value(&self, field: Field) -> String {
        let Some(b) = self.doc.boards.get(self.selected) else { return String::new() };
        let line = |i: usize| match &b.content {
            Content::Destination { lines } => lines.get(i),
            _ => None,
        };
        let shield = |i: usize| match &b.content {
            Content::Gantry(g) => g.shield.as_ref(),
            _ => line(i).and_then(|l| l.shield.as_ref()),
        };
        let street = match &b.content {
            Content::Nomenclature(n) => Some(n),
            _ => None,
        };
        match field {
            Field::Width => b.width.to_string(),
            Field::Height => b.height.to_string(),
            Field::Letter => b.letter.to_string(),
            Field::LineText(i) => line(i).map(|l| l.text.clone()).unwrap_or_default(),
            Field::ShieldNumber(i) => shield(i).map(|s| s.number.clone()).unwrap_or_default(),
            Field::Legend => match &b.content {
                Content::Gantry(g) => g.text.clone(),
                _ => String::new(),
            },
            Field::StreetType => street.map(|n| n.street_type.clone()).unwrap_or_default(),
            Field::Name => street.map(|n| n.name.clone()).unwrap_or_default(),
            Field::Neighborhood => street.map(|n| n.neighborhood.clone()).unwrap_or_default(),
            Field::PostalCode => street.map(|n| n.postal_code.clone()).unwrap_or_default(),
            Field::Delegation => street.map(|n| n.delegation.clone()).unwrap_or_default(),
            Field::Area => street.and_then(|n| n.panel.as_ref()).map(|p| p.area.clone()).unwrap_or_default(),
            Field::Plate => match &b.content {
                Content::Preventive { plate, .. } | Content::Service { plate, .. } | Content::Tourist { plate, .. } => plate.clone(),
                _ => String::new(),
            },
        }
    }

    fn set_value(&mut self, field: Field, v: String, cx: &mut Context<Self>) {
        if v == self.value(field) || self.selected >= self.doc.boards.len() {
            return;
        }
        let number = v.replace(',', ".").parse::<f32>().ok().filter(|n| (1.0..=2000.0).contains(n));
        if matches!(field, Field::Width | Field::Height | Field::Letter) && number.is_none() {
            return;
        }
        self.checkpoint(Some(field));
        let b = &mut self.doc.boards[self.selected];
        match field {
            Field::Width => b.width = number.unwrap(),
            Field::Height => b.height = number.unwrap(),
            Field::Letter => b.letter = number.unwrap(),
            Field::ShieldNumber(i) => {
                if let Some(Some(s)) = shield_slot(b, i) {
                    s.number = v
                }
            }
            _ => match &mut b.content {
                Content::Destination { lines } => {
                    if let Field::LineText(i) = field {
                        lines[i].text = v
                    }
                }
                Content::Gantry(g) => g.text = v,
                Content::Nomenclature(n) => match field {
                    Field::StreetType => n.street_type = v,
                    Field::Name => n.name = v,
                    Field::Neighborhood => n.neighborhood = v,
                    Field::PostalCode => n.postal_code = v,
                    Field::Delegation => n.delegation = v,
                    Field::Area => {
                        if let Some(p) = &mut n.panel {
                            p.area = v
                        }
                    }
                    _ => {}
                },
                Content::Preventive { plate, .. } | Content::Service { plate, .. } | Content::Tourist { plate, .. } => *plate = v,
            },
        }
        if matches!(field, Field::Height | Field::Letter) {
            self.sync_gantry();
        }
        cx.notify();
    }

    fn rebuild_inputs(&mut self, cx: &mut Context<Self>) {
        self.inputs.clear();
        let Some(b) = self.doc.boards.get(self.selected) else { return };
        let mut fields = vec![Field::Width, Field::Height, Field::Letter];
        match &b.content {
            Content::Destination { lines } => {
                for (i, l) in lines.iter().enumerate() {
                    fields.push(Field::LineText(i));
                    if l.shield.is_some() {
                        fields.push(Field::ShieldNumber(i));
                    }
                }
            }
            Content::Gantry(g) => {
                fields.push(Field::Legend);
                if g.shield.is_some() {
                    fields.push(Field::ShieldNumber(0));
                }
            }
            Content::Nomenclature(n) => {
                // Elevated signs hold only the name (and the corner text).
                let elevated = n.model == NomenclatureModel::Elevated;
                fields.push(Field::Name);
                if !elevated {
                    fields.extend([Field::StreetType, Field::Neighborhood, Field::PostalCode]);
                }
                if n.panel.is_none() {
                    fields.push(Field::Delegation);
                } else if !elevated {
                    fields.push(Field::Area);
                }
            }
            _ => fields.push(Field::Plate),
        }
        let (text, bg) = (self.theme.text, self.theme.field);
        for field in fields {
            let value = self.value(field);
            let input = cx.new(|cx| TextInput::new(&value, text, bg, cx));
            let sub = cx.subscribe(&input, move |this, _, e: &Changed, cx| this.set_value(field, e.0.clone(), cx));
            self.inputs.push((field, input, sub));
        }
    }

    // ---- files -------------------------------------------------------------

    /// Runs `then` at once, or after the person agrees to lose unsaved changes.
    fn if_discardable(&mut self, window: &mut Window, cx: &mut Context<Self>, then: fn(&mut Self, &mut Window, &mut Context<Self>)) {
        if !self.dirty() {
            return then(self, window, cx);
        }
        let answer = window.prompt(
            PromptLevel::Warning,
            &self.lang.t("Discard unsaved changes?"),
            None,
            &[self.lang.t("Cancel").as_str(), self.lang.t("Discard").as_str()],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await == Ok(1) {
                this.update_in(cx, |this, window, cx| then(this, window, cx)).ok();
            }
        })
        .detach();
    }

    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.dirty() {
            return true;
        }
        self.if_discardable(window, cx, |this, window, _| {
            this.saved = this.doc.to_json();
            window.remove_window();
        });
        false
    }

    fn new_document(&mut self, cx: &mut Context<Self>) {
        self.doc = Document::default();
        self.saved = self.doc.to_json();
        self.path = None;
        self.selected = 0;
        self.undo.clear();
        self.redo.clear();
        self.rebuild_inputs(cx);
        cx.notify();
    }

    fn choose_file(&mut self, window: &mut Window, cx: &mut Context<Self>, then: impl FnOnce(&mut Self, PathBuf, &mut Context<Self>) + 'static) {
        let paths = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(mut p))) = paths.await
                && let Some(p) = p.pop()
            {
                this.update(cx, |this, cx| {
                    then(this, p, cx);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn save_as_prompt(&mut self, extension: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let dir = self.path.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        let stem = self.path.as_ref().and_then(|p| p.file_stem()).and_then(|s| s.to_str()).unwrap_or("sign");
        let chosen = cx.prompt_for_new_path(&dir, Some(&format!("{stem}.{extension}")));
        cx.spawn_in(window, async move |this, cx| {
            let result = chosen.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(Ok(Some(path))) => this.write(&path, extension),
                    Ok(Err(e)) => this.status = Some(e.to_string()),
                    _ => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn write(&mut self, path: &Path, extension: &str) {
        let scene = layout(&self.doc);
        let title = path.file_stem().and_then(|s| s.to_str()).unwrap_or("sign").to_string();
        let data = match extension {
            "svg" => Ok(svg::to_svg(&scene, 4.0, &title).into_bytes()),
            "dwg" => dwg::to_dwg(&scene),
            _ => Ok(self.doc.to_json().into_bytes()),
        };
        match data.and_then(|d| std::fs::write(path, d).map_err(|e| e.to_string())) {
            Ok(()) => {
                if extension == "senalero" {
                    self.saved = self.doc.to_json();
                    self.path = Some(path.into());
                }
                self.status = Some(format!("{} {}", self.lang.t("Saved:"), path.display()));
            }
            Err(e) => self.status = Some(format!("{}: {e}", self.lang.t("Could not save the file"))),
        }
    }

    // ---- widgets -----------------------------------------------------------

    fn t(&self, s: &'static str) -> String {
        self.lang.t(s)
    }

    fn button(&self, id: impl Into<SharedString>, label: impl Into<SharedString>, active: bool) -> Stateful<Div> {
        let th = self.theme;
        div()
            .id(id.into())
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .text_size(px(13.))
            .bg(if active { th.accent } else { th.button })
            .text_color(if active { th.on_accent } else { th.text })
            .hover(move |s| if active { s } else { s.bg(th.hover) })
            .child(label.into())
    }

    fn checkbox(&self, id: impl Into<SharedString>, label: impl Into<SharedString>, checked: bool) -> Stateful<Div> {
        let th = self.theme;
        let mark = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(16.))
            .rounded_sm()
            .bg(if checked { th.accent } else { th.button })
            .border_1()
            .border_color(if checked { th.accent } else { th.text })
            .text_color(th.on_accent)
            .child(if checked { "✓" } else { "" });
        div()
            .id(id.into())
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .cursor_pointer()
            .text_size(px(13.))
            .child(mark)
            .child(label.into())
    }

    fn command(&self, label: &'static str, action: impl gpui::Action) -> Stateful<Div> {
        self.button(label, self.t(label), false)
            .on_click(move |_, window, cx| window.dispatch_action(action.boxed_clone(), cx))
    }

    fn heading(&self, label: &'static str) -> Div {
        div().pt_3().pb_1().text_size(px(13.)).font_weight(gpui::FontWeight::BOLD).child(self.t(label))
    }

    fn field(&self, label: &'static str, field: Field) -> AnyElement {
        self.field_sized(label, field, None)
    }

    /// A labelled input that fills the row, or is `width` pixels wide.
    fn field_sized(&self, label: &'static str, field: Field, width: Option<f32>) -> AnyElement {
        let Some((_, input, _)) = self.inputs.iter().find(|(f, ..)| *f == field) else {
            return div().into_any_element();
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .pb_1()
            .child(div().w(px(104.)).text_size(px(12.)).text_color(self.theme.dim).child(self.t(label)))
            .child(
                div()
                    .map(|d| match width {
                        Some(w) => d.w(px(w)).flex_none(),
                        None => d.flex_1().min_w_0(),
                    })
                    .border_1()
                    .border_color(self.theme.border)
                    .rounded_md()
                    .child(input.clone()),
            )
            .into_any_element()
    }

    /// Row of mutually exclusive choices that edit the selected board.
    fn choices<T: Copy + PartialEq + 'static>(
        &self,
        id: String,
        options: &[(&'static str, T)],
        current: T,
        cx: &mut Context<Self>,
        set: impl Fn(&mut Board, T) + Clone + 'static,
    ) -> Div {
        let mut row = div().flex().flex_wrap().gap_1().pb_1();
        for (label, value) in options.iter().copied() {
            let set = set.clone();
            let translate = label.chars().any(char::is_alphabetic) && !STATES.contains(&label);
            let text = if translate { self.t(label) } else { label.into() };
            row = row.child(
                self.button(format!("{id}-{label}"), text, value == current)
                    .on_click(cx.listener(move |this, _, _, cx| this.change(cx, |b| set(b, value)))),
            );
        }
        row
    }

    fn layers(&self, cx: &mut Context<Self>) -> Div {
        let mut list = div().flex().flex_col().gap_1();
        for (i, b) in self.doc.boards.iter().enumerate() {
            let name = match &b.content {
                Content::Destination { lines } => format!("SID · {}", lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(", ")),
                Content::Nomenclature(n) => format!("SII · {}", n.name.replace('|', " ")),
                Content::Gantry(g) => {
                    let stage = match g.stage {
                        GantryStage::Advance => "↓",
                        GantryStage::Decision => "↑",
                    };
                    format!("SID-15 {stage} {}", g.text.replace('|', " "))
                }
                Content::Preventive { .. } => "SP".into(),
                Content::Service { .. } => "SIS".into(),
                Content::Tourist { .. } => "SIT".into(),
            };
            let eye = if b.visible { "●" } else { "○" };
            list = list.child(
                div()
                    .flex()
                    .gap_1()
                    .child(self.button(format!("eye{i}"), eye, false).on_click(cx.listener(move |this, _, _, cx| {
                        this.checkpoint(None);
                        this.doc.boards[i].visible = !this.doc.boards[i].visible;
                        cx.notify();
                    })))
                    .child(self.button(format!("layer{i}"), name, i == self.selected).flex_1().min_w_0().truncate().on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.selected = i;
                            this.last_edit = None;
                            this.rebuild_inputs(cx);
                            cx.notify();
                        }),
                    )),
            );
        }
        list.child(
            div()
                .flex()
                .gap_1()
                .child(self.command("Up", MoveUp))
                .child(self.command("Down", MoveDown))
                .child(self.command("Duplicate", DuplicateBoard))
                .child(self.command("Delete", DeleteBoard)),
        )
    }

    fn inspector(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut panel = div()
            .id("sidebar")
            .w(px(360.))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .p_3()
            .bg(self.theme.sidebar)
            .border_l_1()
            .border_color(self.theme.border)
            .child(self.heading("Layers"))
            .child(self.layers(cx));
        let Some(b) = self.doc.boards.get(self.selected) else {
            return panel.child(div().pt_3().child(self.t("Insert a board to start.")));
        };

        // Dimensions
        let mut sizes = div().flex().flex_wrap().gap_1().pb_1();
        for (w, h, letter) in presets(&b.content) {
            let active = b.width == w && b.height == h;
            sizes = sizes.child(self.button(format!("size{w}x{h}"), format!("{w} × {h}"), active).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.change(cx, |b| (b.width, b.height, b.letter) = (w, h, letter));
                },
            )));
        }
        panel = panel
            .child(self.heading("Dimensions (cm)"))
            .child(sizes)
            .child(self.field(tk("Width"), Field::Width))
            .child(self.field(tk("Height"), Field::Height))
            .child(self.field(tk("Letter height"), Field::Letter));

        // Weight: bold series unless it is a street name or a cycle route.
        let (bold, cycle) = (b.is_bold(), b.cycle_route);
        let mut weight = div().flex().flex_wrap().gap_1().pt_1().child(
            self.button("bold", self.t("Bold"), bold)
                .on_click(cx.listener(move |this, _, _, cx| this.change(cx, |b| b.bold = Some(!bold)))),
        );
        if !matches!(b.content, Content::Nomenclature(_) | Content::Gantry(_)) {
            weight = weight.child(self.button("cycle", self.t("Cycle Route"), cycle).on_click(cx.listener(
                move |this, _, _, cx| this.change(cx, |b| (b.cycle_route, b.bold) = (!cycle, None)),
            )));
        }
        panel = panel.child(weight);

        const ARROWS: [(&str, Arrow); 8] = [
            ("∅", Arrow::None), ("↑", Arrow::Up), ("←", Arrow::Left), ("→", Arrow::Right),
            ("↖", Arrow::UpLeft), ("↗", Arrow::UpRight), ("↶", Arrow::UTurnLeft), ("↷", Arrow::UTurnRight),
        ];
        const SIDES: [(&str, Side); 2] = [("Left", Side::Left), ("Right", Side::Right)];
        let _ = (tk("Left"), tk("Right"));

        match &b.content {
            Content::Destination { lines } => {
                for (i, l) in lines.iter().enumerate() {
                    fn line(b: &mut Board, i: usize, f: impl FnOnce(&mut DestinationLine)) {
                        if let Content::Destination { lines } = &mut b.content
                            && let Some(l) = lines.get_mut(i)
                        {
                            f(l)
                        }
                    }
                    panel = panel
                        .child(self.heading("Destination"))
                        .child(self.field(tk("Text"), Field::LineText(i)))
                        .child(self.choices(format!("arrow{i}"), &ARROWS, l.arrow, cx, move |b, v| line(b, i, |l| l.arrow = v)))
                        .child(self.choices(format!("aside{i}"), &SIDES, l.arrow_side, cx, move |b, v| line(b, i, |l| l.arrow_side = v)));
                    panel = self.shield_controls(panel, i, l.shield.as_ref(), cx);
                }
                panel = panel.child(
                    div()
                        .pt_2()
                        .flex()
                        .gap_1()
                        .child(self.button("addline", self.t("Add Line"), false).on_click(cx.listener(|this, _, _, cx| {
                            this.change(cx, |b| {
                                if let Content::Destination { lines } = &mut b.content
                                    && lines.len() < 3
                                {
                                    b.height += b.height / lines.len().max(1) as f32;
                                    lines.push(DestinationLine { text: "Destino".into(), arrow: Arrow::Right, arrow_side: Side::Right, shield: None });
                                }
                            })
                        })))
                        .child(self.button("delline", self.t("Remove Line"), false).on_click(cx.listener(|this, _, _, cx| {
                            this.change(cx, |b| {
                                if let Content::Destination { lines } = &mut b.content
                                    && lines.len() > 1
                                {
                                    b.height -= b.height / lines.len() as f32;
                                    lines.pop();
                                }
                            })
                        }))),
                );
            }
            Content::Gantry(g) => {
                const STAGES: [(&str, GantryStage); 2] = [("Advance", GantryStage::Advance), ("Decision", GantryStage::Decision)];
                const TURNS: [(&str, Arrow); 5] = [
                    ("↑", Arrow::Up), ("←", Arrow::Left), ("→", Arrow::Right), ("↖", Arrow::UpLeft), ("↗", Arrow::UpRight),
                ];
                const LINES: [(&str, NameLines); 3] =
                    [("Automatic", NameLines::Auto), ("One Line", NameLines::One), ("Two Lines", NameLines::Two)];
                let _ = (tk("Advance"), tk("Decision"));
                fn gantry(b: &mut Board, f: impl FnOnce(&mut Gantry)) {
                    if let Content::Gantry(g) = &mut b.content {
                        f(g)
                    }
                }
                panel = panel
                    .child(self.heading("Gantry Sign (SID-15)"))
                    .child(self.choices("stage".into(), &STAGES, g.stage, cx, |b, v| gantry(b, |g| g.stage = v)))
                    .child(self.field(tk("Text"), Field::Legend))
                    .child(div().pt_1().text_size(px(12.)).text_color(self.theme.dim).child(self.t("Name lines (| sets the break)")))
                    .child(self.choices("glines".into(), &LINES, g.name_lines, cx, |b, v| gantry(b, |g| g.name_lines = v)));
                if g.stage == GantryStage::Decision {
                    panel = panel
                        .child(self.heading("Arrow"))
                        .child(self.choices("garrow".into(), &TURNS, g.arrow, cx, |b, v| {
                            gantry(b, |g| {
                                // The arrow goes on the side it points to.
                                g.arrow = v;
                                g.arrow_side = if matches!(v, Arrow::Right | Arrow::UpRight) { Side::Right } else { Side::Left };
                            })
                        }))
                        .child(self.choices("gaside".into(), &SIDES, g.arrow_side, cx, |b, v| gantry(b, |g| g.arrow_side = v)));
                }
                panel = self.shield_controls(panel, 0, g.shield.as_ref(), cx);
                panel = panel.child(
                    div()
                        .pt_2()
                        .text_size(px(12.))
                        .text_color(self.theme.dim)
                        .child(self.t("One board per lane, listed from left to right.")),
                );
            }
            Content::Nomenclature(n) => {
                const MODELS: [(&str, NomenclatureModel); 3] = [
                    ("On post", NomenclatureModel::Post),
                    ("On wall", NomenclatureModel::Wall),
                    ("Elevated", NomenclatureModel::Elevated),
                ];
                const CORNERS: [(&str, Corner); 4] = [
                    ("↖", Corner::TopLeft), ("↗", Corner::TopRight), ("↙", Corner::BottomLeft), ("↘", Corner::BottomRight),
                ];
                const DIRECTIONS: [(&str, Arrow); 3] = [("↔", Arrow::Both), ("←", Arrow::Left), ("→", Arrow::Right)];
                let _ = (tk("On post"), tk("On wall"), tk("Elevated"));
                fn street(b: &mut Board, f: impl FnOnce(&mut Nomenclature)) {
                    if let Content::Nomenclature(n) = &mut b.content {
                        f(n)
                    }
                }
                panel = panel
                    .child(self.heading("Street Name Sign"))
                    .child(self.choices("model".into(), &MODELS, n.model, cx, |b, v| {
                        street(b, |n| n.model = v);
                        let (w, h, l) = presets(&b.content)[0];
                        (b.width, b.height, b.letter) = (w, h, l);
                    }))
                    .child(self.field(tk("Street type"), Field::StreetType))
                    .child(self.field(tk("Street name"), Field::Name))
                    .child(self.field(tk("Neighborhood"), Field::Neighborhood))
                    .child(self.field(tk("Postal code"), Field::PostalCode));
                // Elevated signs always hold the name in one line.
                if n.model != NomenclatureModel::Elevated {
                    const LINES: [(&str, NameLines); 3] = [
                        ("Automatic", NameLines::Auto),
                        ("One Line", NameLines::One),
                        ("Two Lines", NameLines::Two),
                    ];
                    let _ = (tk("Automatic"), tk("One Line"), tk("Two Lines"));
                    panel = panel
                        .child(div().pt_1().text_size(px(12.)).text_color(self.theme.dim).child(self.t("Name lines (| sets the break)")))
                        .child(self.choices("namelines".into(), &LINES, n.name_lines, cx, |b, v| street(b, |n| n.name_lines = v)));
                }
                panel = panel
                    .child(self.heading("Direction Panel"))
                    .child(self.button("panel", self.t("Separate panel"), n.panel.is_some()).on_click(cx.listener(|this, _, _, cx| {
                        this.change(cx, |b| {
                            street(b, |n| {
                                n.panel = match n.panel {
                                    Some(_) => None,
                                    None => Some(DirectionPanel { area: "Aguascalientes".into(), arrow: Arrow::Both, side: Side::Left }),
                                }
                            })
                        })
                    })));
                if let Some(p) = &n.panel {
                    panel = panel
                        .child(self.field(tk("Municipality"), Field::Area))
                        .child(self.choices("pdir".into(), &DIRECTIONS, p.arrow, cx, |b, v| {
                            street(b, |n| {
                                if let Some(p) = &mut n.panel {
                                    p.arrow = v
                                }
                            })
                        }))
                        .child(self.choices("pside".into(), &SIDES, p.side, cx, |b, v| {
                            street(b, |n| {
                                if let Some(p) = &mut n.panel {
                                    p.side = v
                                }
                            })
                        }));
                } else {
                    panel = panel
                        .child(self.heading("Aguascalientes"))
                        .child(self.field(tk("Borough"), Field::Delegation))
                        .child(self.choices("corner".into(), &CORNERS, n.delegation_corner, cx, |b, v| {
                            street(b, |n| n.delegation_corner = v)
                        }));
                }
            }
            Content::Preventive { arrow, pictogram, .. }
            | Content::Service { arrow, pictogram, .. }
            | Content::Tourist { arrow, pictogram, .. } => {
                fn set(b: &mut Board, arrow: Option<Arrow>, picture: Option<Option<String>>) {
                    if let Content::Preventive { arrow: a, pictogram: p, .. }
                    | Content::Service { arrow: a, pictogram: p, .. }
                    | Content::Tourist { arrow: a, pictogram: p, .. } = &mut b.content
                    {
                        if let Some(v) = arrow {
                            *a = v
                        }
                        if let Some(v) = picture {
                            *p = v
                        }
                    }
                }
                let file = pictogram.as_deref().and_then(|p| Path::new(p).file_name()).and_then(|f| f.to_str());
                panel = panel
                    .child(self.heading("Arrow"))
                    .child(self.choices("sq".into(), &ARROWS, *arrow, cx, |b, v| set(b, Some(v), None)))
                    .child(self.heading("Pictogram"))
                    .child(div().text_size(px(12.)).text_color(self.theme.dim).child(
                        file.map(str::to_string).unwrap_or_else(|| self.t("None")),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .py_1()
                            .child(self.button("pick", self.t("Choose SVG…"), false).on_click(cx.listener(|this, _, window, cx| {
                                this.choose_file(window, cx, |this, path, cx| {
                                    let path = path.to_string_lossy().into_owned();
                                    this.change(cx, |b| set(b, None, Some(Some(path))));
                                })
                            })))
                            .child(self.button("nopick", self.t("Remove"), false).on_click(cx.listener(|this, _, _, cx| {
                                this.change(cx, |b| set(b, None, Some(None)))
                            }))),
                    )
                    .child(self.field(tk("Plate text"), Field::Plate));
            }
        }
        panel
    }

    /// Route shield of destination line `i`, or of a gantry board.
    fn shield_controls(&self, panel: Stateful<Div>, i: usize, shield: Option<&Shield>, cx: &mut Context<Self>) -> Stateful<Div> {
        const KINDS: [(&str, ShieldKind); 4] = [
            ("Federal", ShieldKind::Federal),
            ("State", ShieldKind::State),
            ("Rural", ShieldKind::Rural),
            ("Cycle", ShieldKind::Cycle),
        ];
        const SIDES: [(&str, Side); 2] = [("Left", Side::Left), ("Right", Side::Right)];
        let _ = (tk("Federal"), tk("State"), tk("Rural"), tk("Cycle"));
        fn edit(b: &mut Board, i: usize, f: impl FnOnce(&mut Shield)) {
            if let Some(Some(s)) = shield_slot(b, i) {
                f(s)
            }
        }
        let mut panel = panel.child(self.button(format!("shield{i}"), self.t("Route Shield"), shield.is_some()).on_click(
            cx.listener(move |this, _, _, cx| {
                this.change(cx, |b| {
                    if let Some(slot) = shield_slot(b, i) {
                        *slot = match slot {
                            Some(_) => None,
                            None => Some(Shield::new(ShieldKind::Federal, "45", "", Side::Left)),
                        }
                    }
                })
            }),
        ));
        let Some(s) = shield else { return panel };
        panel = panel.child(div().pt_1().child(self.choices(format!("kind{i}"), &KINDS, s.kind, cx, move |b, v| {
            // The cycle shield marks the board as a cycle route (regular weight).
            let was = shield_slot(b, i).and_then(|s| s.as_ref()).map(|s| s.kind);
            if (v == ShieldKind::Cycle) != (was == Some(ShieldKind::Cycle)) {
                (b.cycle_route, b.bold) = (v == ShieldKind::Cycle, None);
            }
            edit(b, i, |s| s.kind = v)
        })));
        if s.kind == ShieldKind::State {
            let states: Vec<(&'static str, &'static str)> = STATES.iter().map(|a| (*a, *a)).collect();
            let current = STATES.iter().copied().find(|a| *a == s.state).unwrap_or("");
            panel = panel.child(self.choices(format!("state{i}"), &states, current, cx, move |b, v| {
                edit(b, i, |s| s.state = v.into())
            }));
        }
        // Road numbers have three digits at most.
        let mut row = div().flex().items_center().gap_3().child(self.field_sized(
            tk("Route number"),
            Field::ShieldNumber(i),
            Some(52.),
        ));
        // "D" is the only suffix in the Manual, for federal and state toll roads.
        if matches!(s.kind, ShieldKind::Federal | ShieldKind::State) {
            let toll = !s.suffix.is_empty();
            row = row.child(self.checkbox(format!("toll{i}"), self.t("Toll Road (D)"), toll).pt_0().on_click(cx.listener(
                move |this, _, _, cx| {
                    this.change(cx, |b| edit(b, i, |s| s.suffix = if toll { String::new() } else { "D".into() }))
                },
            )));
        }
        panel
            .child(row)
            .child(self.choices(format!("sside{i}"), &SIDES, s.side, cx, move |b, v| edit(b, i, |s| s.side = v)))
    }

    fn menubar(&self, cx: &mut Context<Self>) -> Div {
        let mut bar = div().flex().gap_1().px_2().py_1().bg(self.theme.bar);
        for (i, (title, _)) in menus().into_iter().enumerate() {
            bar = bar.child(self.button(title, self.t(title), self.open_menu == Some(i)).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.open_menu = if this.open_menu == Some(i) { None } else { Some(i) };
                    cx.notify();
                },
            )));
        }
        bar
    }

    fn dropdown(&self, index: usize, cx: &mut Context<Self>) -> Div {
        let mut list = div()
            .absolute()
            .top(px(2.))
            .left(px(8. + 64. * index as f32))
            .w(px(300.))
            .p_1()
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(self.theme.border)
            .bg(self.theme.bar)
            .shadow_lg()
            .occlude();
        let (_, entries) = menus().swap_remove(index);
        for entry in entries {
            list = list.child(match entry {
                Some((label, action, key)) => div()
                    .id(label)
                    .flex()
                    .justify_between()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .text_size(px(13.))
                    .hover({
                        let c = self.theme.hover;
                        move |s| s.bg(c)
                    })
                    .child(self.t(label))
                    .child(div().text_color(self.theme.dim).child(shortcut(key)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_menu = None;
                        window.dispatch_action(action.boxed_clone(), cx);
                        cx.notify();
                    }))
                    .into_any_element(),
                None => div().h(px(1.)).my_1().bg(self.theme.border).into_any_element(),
            });
        }
        list
    }

    fn toolbar(&self) -> Div {
        let group = || div().flex().gap_1();
        div()
            .flex()
            .flex_wrap()
            .gap_3()
            .px_2()
            .py_2()
            .bg(self.theme.bar)
            .border_b_1()
            .border_color(self.theme.border)
            .child(group().child(self.command("New", NewDocument)).child(self.command("Open…", Open)).child(self.command("Save", Save)))
            .child(
                group()
                    .child(self.command("+ SID", AddDestination))
                    .child(self.command("+ Gantry", AddGantry))
                    .child(self.command("+ Street", AddStreet))
                    .child(self.command("+ SP", AddPreventive))
                    .child(self.command("+ SIS", AddService))
                    .child(self.command("+ SIT", AddTourist)),
            )
            .child(group().child(self.command("Undo", Undo)).child(self.command("Redo", Redo)))
            .child(
                group()
                    .child(self.command("−", ZoomOut))
                    .child(self.command("Fit", ZoomFit))
                    .child(self.command("+", ZoomIn))
                    .child(self.button("grid", self.t("Grid"), self.grid).on_click(|_, w, cx| w.dispatch_action(Box::new(ToggleGrid), cx))),
            )
            .child(div().flex_1())
            .child(group().child(self.command("SVG", ExportSvg)).child(self.command("DWG", ExportDwg)))
    }

    fn canvas(&mut self, window: &Window) -> (Stateful<Div>, Vec<Warning>) {
        let scene = layout(&self.doc);
        if self.fit {
            let view = window.viewport_size();
            let w = f32::from(view.width) - if self.sidebar { 360. } else { 0. } - 80.;
            let h = f32::from(view.height) - 200.;
            self.zoom = (w / scene.width / BASE).min(h / scene.height / BASE).clamp(0.05, 8.0);
        }
        let k = BASE * self.zoom;
        let mut source = svg::to_svg(&scene, k, "preview");
        if self.grid {
            // Retícula every 10 cm, only on screen.
            let mut lines = String::new();
            let step = 10.0;
            for i in 0..=(scene.width / step) as u32 {
                let x = i as f32 * step;
                lines += &format!("M{x} 0V{}", scene.height);
            }
            for i in 0..=(scene.height / step) as u32 {
                let y = i as f32 * step;
                lines += &format!("M0 {y}H{}", scene.width);
            }
            source = source.replace(
                "</svg>",
                &format!("<path fill=\"none\" stroke=\"#ff00aa\" stroke-width=\"{}\" d=\"{lines}\"/></svg>", 1.0 / k),
            );
        }
        if self.preview.as_ref().is_none_or(|(s, _)| *s != source) {
            let image = Arc::new(Image::from_bytes(ImageFormat::Svg, source.clone().into_bytes()));
            self.preview = Some((source, image));
        }
        let image = self.preview.as_ref().unwrap().1.clone();
        let area = div()
            .id("canvas")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_scroll()
            .p_8()
            .bg(self.theme.canvas)
            .child(img(image).flex_none().w(px(scene.width * k)).h(px(scene.height * k)));
        (area, scene.warnings)
    }
}

/// Where the shield of destination line `i`, or of a gantry board, is kept.
fn shield_slot(b: &mut Board, i: usize) -> Option<&mut Option<Shield>> {
    match &mut b.content {
        Content::Destination { lines } => lines.get_mut(i).map(|l| &mut l.shield),
        Content::Gantry(g) => Some(&mut g.shield),
        _ => None,
    }
}

/// Pictures of the help pages: `![text](../img/name.svg)`.
fn help_image(line: &str) -> Option<Arc<Image>> {
    static SHEETS: [(&str, &[u8]); 5] = [
        ("names-1.svg", include_bytes!("../../../help/img/names-1.svg")),
        ("names-2.svg", include_bytes!("../../../help/img/names-2.svg")),
        ("names-3.svg", include_bytes!("../../../help/img/names-3.svg")),
        ("gantry-1.svg", include_bytes!("../../../help/img/gantry-1.svg")),
        ("gantry-2.svg", include_bytes!("../../../help/img/gantry-2.svg")),
    ];
    let file = line.strip_prefix("![")?.rsplit_once("](../img/")?.1.strip_suffix(')')?;
    let (_, data) = SHEETS.iter().find(|(name, _)| *name == file)?;
    Some(Arc::new(Image::from_bytes(ImageFormat::Svg, data.to_vec())))
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = self.theme;
        let (canvas, warnings) = self.canvas(window);
        let mut status = self.status.clone().unwrap_or_default();
        if let Some(w) = warnings.first() {
            status = match w {
                Warning::TextShrunk(s) => format!("{} “{s}”", self.t("Letter reduced below the set height to fit:")),
                Warning::BoardTooLow(s) => format!("{} “{s}”", self.t("The board is too low for the lines of")),
                Warning::Pictogram(s) => format!("{} {s}", self.t("Could not load the pictogram:")),
            };
        }
        let zoom = format!("{}{}%", (self.zoom * 100.0).round(), if self.lang.spanish { "\u{a0}" } else { "" });
        let name = self.path.as_ref().and_then(|p| p.file_name()).and_then(|f| f.to_str()).map(str::to_string)
            .unwrap_or_else(|| self.t("Untitled Document"));
        window.set_window_title(&format!("{name}{} — Señalero", if self.dirty() { " •" } else { "" }));

        let body = if self.help {
            let text = if self.lang.spanish {
                include_str!("../../../help/es/compound-signs.md")
            } else {
                include_str!("../../../help/en/compound-signs.md")
            };
            div().flex_1().min_h_0().child(
                div().id("help").size_full().overflow_y_scroll().p_8().child(
                    div().max_w(px(720.)).flex().flex_col().children(
                        text.lines().map(|l| {
                            if let Some(image) = help_image(l) {
                                return div().py_2().child(img(image).w_full());
                            }
                            let title = l.trim_start_matches('#');
                            let level = l.len() - title.len();
                            let line = div().min_h(px(12.)).child(title.trim_start().to_string());
                            match level {
                                0 => line,
                                1 => line.text_size(px(22.)).font_weight(gpui::FontWeight::BOLD),
                                _ => line.pt_3().font_weight(gpui::FontWeight::BOLD),
                            }
                        }),
                    ),
                ),
            )
        } else {
            let mut row = div().flex().flex_1().min_h_0().child(canvas);
            if self.sidebar {
                row = row.child(self.inspector(cx));
            }
            row
        };

        let mut root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(th.window)
            .text_color(th.text)
            .track_focus(&self.focus)
            .key_context("Editor")
            .on_action(cx.listener(|this, _: &NewDocument, w, cx| this.if_discardable(w, cx, |this, _, cx| this.new_document(cx))))
            .on_action(cx.listener(|this, _: &Open, w, cx| {
                this.if_discardable(w, cx, |this, w, cx| {
                    this.choose_file(w, cx, |this, p, cx| {
                        this.load(&p);
                        this.rebuild_inputs(cx);
                    })
                })
            }))
            .on_action(cx.listener(|this, _: &Save, w, cx| match this.path.clone() {
                Some(p) => {
                    this.write(&p, "senalero");
                    cx.notify();
                }
                None => this.save_as_prompt("senalero", w, cx),
            }))
            .on_action(cx.listener(|this, _: &SaveAs, w, cx| this.save_as_prompt("senalero", w, cx)))
            .on_action(cx.listener(|this, _: &ExportSvg, w, cx| this.save_as_prompt("svg", w, cx)))
            .on_action(cx.listener(|this, _: &ExportDwg, w, cx| this.save_as_prompt("dwg", w, cx)))
            .on_action(cx.listener(|this, _: &Quit, w, cx| {
                if this.request_close(w, cx) {
                    cx.quit();
                }
            }))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.step_history(true, cx)))
            .on_action(cx.listener(|this, _: &Redo, _, cx| this.step_history(false, cx)))
            .on_action(cx.listener(|this, _: &DuplicateBoard, _, cx| {
                if let Some(b) = this.doc.boards.get(this.selected).cloned() {
                    this.add(b, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteBoard, _, cx| {
                if this.selected < this.doc.boards.len() {
                    this.checkpoint(None);
                    this.doc.boards.remove(this.selected);
                    this.selected = this.selected.saturating_sub(1);
                    this.rebuild_inputs(cx);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &MoveUp, _, cx| this.move_board(-1, cx)))
            .on_action(cx.listener(|this, _: &MoveDown, _, cx| this.move_board(1, cx)))
            .on_action(cx.listener(|this, _: &AddDestination, _, cx| this.add(Board::destination("Destino"), cx)))
            .on_action(cx.listener(|this, _: &AddGantry, _, cx| {
                // The toolbar button keeps adding to the gantry in hand.
                let stage = this.doc.boards.get(this.selected).and_then(Board::gantry_stage);
                this.add(Board::gantry(stage.unwrap_or(GantryStage::Advance), "Destino"), cx)
            }))
            .on_action(cx.listener(|this, _: &AddAdvanceGantry, _, cx| this.add(Board::gantry(GantryStage::Advance, "Destino"), cx)))
            .on_action(cx.listener(|this, _: &AddDecisionGantry, _, cx| this.add(Board::gantry(GantryStage::Decision, "Destino"), cx)))
            .on_action(cx.listener(|this, _: &AddStreet, _, cx| this.add(Board::nomenclature(), cx)))
            .on_action(cx.listener(|this, _: &AddPreventive, _, cx| this.add(Board::preventive(), cx)))
            .on_action(cx.listener(|this, _: &AddService, _, cx| this.add(Board::service(), cx)))
            .on_action(cx.listener(|this, _: &AddTourist, _, cx| this.add(Board::tourist(), cx)))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| {
                (this.fit, this.zoom) = (false, (this.zoom * 1.25).min(8.0));
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| {
                (this.fit, this.zoom) = (false, (this.zoom / 1.25).max(0.05));
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ZoomActual, _, cx| {
                (this.fit, this.zoom) = (false, 1.0);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ZoomFit, _, cx| {
                this.fit = true;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleGrid, _, cx| {
                this.grid = !this.grid;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.sidebar = !this.sidebar;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleLanguage, _, cx| {
                this.lang = Lang::new(!this.lang.spanish);
                set_native(&this.lang, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &Help, _, cx| {
                this.help = !this.help;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &Cancel, window, cx| {
                this.help = false;
                this.open_menu = None;
                window.focus(&this.focus, cx);
                cx.notify();
            }));
        if !cfg!(target_os = "macos") {
            root = root.child(self.menubar(cx));
        }
        root = root.child(self.toolbar());
        let mut middle = div().relative().flex().flex_col().flex_1().min_h_0().child(body);
        if let Some(i) = self.open_menu {
            middle = middle.child(self.dropdown(i, cx));
        }
        root.child(middle).child(
            div()
                .flex()
                .justify_between()
                .px_3()
                .py_1()
                .text_size(px(12.))
                .bg(th.bar)
                .child(div().text_color(if warnings.is_empty() { th.dim } else { th.warning }).child(status))
                .child(div().text_color(th.dim).child(zoom)),
        )
    }
}
