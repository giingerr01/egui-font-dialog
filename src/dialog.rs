use crate::{FamilyInfo, FontCatalog, FontChoice, FontInstaller, FontSelection};
use std::sync::{Arc, mpsc};

const DEFAULT_LABEL: &str = "Default";
const MONOSPACE_LABEL: &str = "Monospace (built-in)";

const FONT_W: f32 = 200.0;
const STYLE_W: f32 = 130.0;
const SIZE_W: f32 = 60.0;
const LIST_H: f32 = 150.0;

/// The sizes shown in the Size list (same as Windows).
const SIZES: &[u16] = &[8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72];
const MIN_SIZE: u16 = 1;
const MAX_SIZE: u16 = 200;

enum Scan {
    Idle,
    Running(mpsc::Receiver<FontCatalog>),
    Done(Arc<FontCatalog>),
}

pub struct FontDialog {
    open: bool,
    scan: Scan,
    installer: FontInstaller,
    /// What the user has picked so far. Only given back when they press OK.
    draft: FontChoice,
    /// The text inside the Font box.
    font_text: String,
    /// The text inside the Size box.
    size_text: String,
    /// When true, the Font list scrolls to the picked font on the next draw.
    reveal: bool,
}

impl Default for FontDialog {
    fn default() -> Self {
        Self {
            open: false,
            scan: Scan::Idle,
            installer: FontInstaller::new(),
            draft: FontChoice::default(),
            font_text: String::new(),
            size_text: String::new(),
            reveal: false,
        }
    }
}

impl FontDialog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives you the font (name + size) to draw your text with.
    /// Use it every frame for any text that should follow the user's choice.
    pub fn font_id(
        &mut self,
        ctx: &egui::Context,
        choice: &FontChoice,
        fallback: egui::FontId,
    ) -> egui::FontId {
        let catalog = self.catalog(ctx);
        self.resolved_font_id(ctx, choice, catalog.as_deref(), fallback)
    }

    /// Opens the dialog, starting from the user's current choice.
    pub fn open(&mut self, current: FontChoice) {
        self.font_text = selection_label(&current.selection).to_owned();
        self.size_text = current.size_pt.map(|s| s.to_string()).unwrap_or_default();
        self.draft = current;
        self.reveal = true;
        self.open = true;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    fn resolved_font_id(
        &mut self,
        ctx: &egui::Context,
        choice: &FontChoice,
        catalog: Option<&FontCatalog>,
        fallback: egui::FontId,
    ) -> egui::FontId {
        let family = match &choice.selection {
            FontSelection::Default => fallback.family.clone(),
            FontSelection::Monospace => egui::FontFamily::Monospace,
            FontSelection::System(name) => catalog
                .and_then(|catalog| {
                    self.installer
                        .family(ctx, catalog, name, choice.style.as_deref())
                })
                .unwrap_or_else(|| fallback.family.clone()),
        };
        egui::FontId::new(choice.size_pt.map_or(fallback.size, f32::from), family)
    }

    /// Returns the system font catalog once its background scan has finished.
    ///
    /// The first call starts the scan and returns `None` until it completes.
    /// The dialog and the application share this catalog, so calling this does
    /// not start an additional scan.
    pub fn catalog(&mut self, ctx: &egui::Context) -> Option<Arc<FontCatalog>> {
        match &self.scan {
            Scan::Idle => {
                let (tx, rx) = mpsc::channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(FontCatalog::scan());
                    ctx.request_repaint();
                });
                self.scan = Scan::Running(rx);
            }

            Scan::Running(rx) => {
                if let Ok(catalog) = rx.try_recv() {
                    self.scan = Scan::Done(Arc::new(catalog));
                }
            }
            Scan::Done(_) => {}
        }
        match &self.scan {
            Scan::Done(catalog) => Some(catalog.clone()),
            _ => None,
        }
    }

    /// Call this after your app replaces egui's fonts with `ctx.set_fonts`.
    ///
    /// This clears the dialog's record of installed preview fonts so they can
    /// be installed again into egui's new font definitions.
    pub fn fonts_were_replaced(&mut self) {
        self.installer.reset();
    }

    /// Draws the dialog. Call it every frame.
    /// Gives back `Some(choice)` on the frame the user presses OK, otherwise `None`.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<FontChoice> {
        if !self.open {
            return None;
        }
        let catalog = self.catalog(ctx);
        let mut window_open = true;
        let mut result = None;
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        egui::Window::new("Choose font")
            .open(&mut window_open)
            .collapsible(false)
            .resizable(true)
            .show(ctx, |ui| {
                match &catalog {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Reading system fonts…");
                        });
                    }
                    Some(catalog) => {
                        let families = catalog.families();
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(FONT_W);
                                self.font_column(ui, families);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(STYLE_W);
                                self.style_column(ui, families);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(SIZE_W);
                                self.size_column(ui);
                            });
                        });
                    }
                }

                ui.separator();
                let draft = self.draft.clone();
                let font = self.resolved_font_id(
                    ctx,
                    &draft,
                    catalog.as_deref(),
                    egui::FontId::proportional(14.0),
                );
                ui.label(draft.rich_text(
                    "The quick brown fox jumps over the lazy dog 0123456789",
                    font,
                ));

                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("OK").clicked() {
                        result = Some(self.draft.clone());
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
            });

        if result.is_some() || close || !window_open {
            self.open = false;
        }
        result
    }

    /// The left column: a text box on top and the list of fonts below it.
    ///
    /// Typing in the box jumps the list to the first font that starts with
    /// what you typed. Clicking a font fills the box with its name.
    fn font_column(&mut self, ui: &mut egui::Ui, families: &[FamilyInfo]) {
        ui.label("Font:");
        let edit = ui.add(egui::TextEdit::singleline(&mut self.font_text).desired_width(FONT_W));
        if edit.changed() {
            if let Some(row) = find_row(families, &self.font_text) {
                self.draft.selection = row_selection(families, row);
                self.fix_style(families);
                self.reveal = true;
            }
        }

        let selected = selected_row(families, &self.draft.selection);
        let row_h = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
        let mut area = egui::ScrollArea::vertical()
            .id_salt("font_list")
            .auto_shrink([false, false])
            .min_scrolled_height(LIST_H)
            .max_height(LIST_H);
        if self.reveal {
            if let Some(row) = selected {
                area =
                    area.vertical_scroll_offset(row as f32 * (row_h + ui.spacing().item_spacing.y));
            }
            self.reveal = false;
        }
        area.show_rows(ui, row_h, row_count(families), |ui, range| {
            for row in range {
                let label = row_label(families, row);
                if ui.selectable_label(selected == Some(row), label).clicked() {
                    self.draft.selection = row_selection(families, row);
                    self.font_text = label.to_owned();
                    self.fix_style(families);
                }
            }
        });
    }

    /// The middle column: shows the picked style and lists the styles
    /// that the picked font really has.
    fn style_column(&mut self, ui: &mut egui::Ui, families: &[FamilyInfo]) {
        let names = style_names(families, &self.draft.selection);
        let current = match &self.draft.style {
            Some(style) => style.clone(),
            None => default_style_name(families, &self.draft.selection),
        };

        ui.label("Font style:");
        let mut shown = current.as_str();
        ui.add(egui::TextEdit::singleline(&mut shown).desired_width(STYLE_W));

        egui::ScrollArea::vertical()
            .id_salt("style_list")
            .auto_shrink([false, false])
            .min_scrolled_height(LIST_H)
            .max_height(LIST_H)
            .show(ui, |ui| {
                for name in names {
                    if ui.selectable_label(name == current, name).clicked() {
                        self.draft.style = (name != "Regular").then(|| name.to_owned());
                    }
                }
            });
    }

    /// The right column: a text box for any size, and a list of common sizes.
    /// Clearing the box means "use the app's normal size".
    fn size_column(&mut self, ui: &mut egui::Ui) {
        ui.label("Size:");
        let edit = ui.add(egui::TextEdit::singleline(&mut self.size_text).desired_width(SIZE_W));
        if edit.changed() {
            let text = self.size_text.trim();
            if text.is_empty() {
                self.draft.size_pt = None;
            } else if let Ok(size) = text.parse::<u16>() {
                if (MIN_SIZE..=MAX_SIZE).contains(&size) {
                    self.draft.size_pt = Some(size);
                }
            }
        }

        egui::ScrollArea::vertical()
            .id_salt("size_list")
            .auto_shrink([false, false])
            .min_scrolled_height(LIST_H)
            .max_height(LIST_H)
            .show(ui, |ui| {
                for &size in SIZES {
                    let selected = self.draft.size_pt == Some(size);
                    if ui.selectable_label(selected, size.to_string()).clicked() {
                        self.draft.size_pt = Some(size);
                        self.size_text = size.to_string();
                    }
                }
            });
    }

    /// After the font changes: if the new font doesn't have the style we had
    /// (for example "Bold"), go back to Regular.
    fn fix_style(&mut self, families: &[FamilyInfo]) {
        let names = style_names(families, &self.draft.selection);
        if let Some(style) = &self.draft.style {
            if !names.contains(&style.as_str()) {
                self.draft.style = None;
            }
        }
    }
}

/// The text shown for a font in the Font list and the Font box.
fn selection_label(selection: &FontSelection) -> &str {
    match selection {
        FontSelection::Default => DEFAULT_LABEL,
        FontSelection::Monospace => MONOSPACE_LABEL,
        FontSelection::System(name) => name,
    }
}

/// How many rows the Font list has: two built-in choices plus every system font.
fn row_count(families: &[FamilyInfo]) -> usize {
    families.len() + 2
}

/// The text of row number `row`. Row 0 is "Default", row 1 is "Monospace".
fn row_label(families: &[FamilyInfo], row: usize) -> &str {
    match row {
        0 => DEFAULT_LABEL,
        1 => MONOSPACE_LABEL,
        n => &families[n - 2].name,
    }
}

/// The choice that row number `row` stands for.
fn row_selection(families: &[FamilyInfo], row: usize) -> FontSelection {
    match row {
        0 => FontSelection::Default,
        1 => FontSelection::Monospace,
        n => FontSelection::System(families[n - 2].name.clone()),
    }
}

/// Which row is the picked font? `None` if that font isn't installed.
fn selected_row(families: &[FamilyInfo], selection: &FontSelection) -> Option<usize> {
    match selection {
        FontSelection::Default => Some(0),
        FontSelection::Monospace => Some(1),
        FontSelection::System(name) => families
            .binary_search_by(|f| f.name.as_str().cmp(name.as_str()))
            .ok()
            .map(|i| i + 2),
    }
}

/// Finds the first row whose text starts with `text` (ignoring big/small
/// letters and spaces around). `None` if the text is empty or nothing matches.
fn find_row(families: &[FamilyInfo], text: &str) -> Option<usize> {
    let text = text.trim().to_lowercase();
    if text.is_empty() {
        return None;
    }
    (0..row_count(families)).find(|&row| row_label(families, row).to_lowercase().starts_with(&text))
}

/// The style names the picked font has. The built-in fonts only have "Regular".
fn style_names<'a>(families: &'a [FamilyInfo], selection: &FontSelection) -> Vec<&'a str> {
    let faces = match selection {
        FontSelection::System(name) => families
            .binary_search_by(|f| f.name.as_str().cmp(name.as_str()))
            .ok()
            .map(|i| families[i].face.as_slice()),
        _ => None,
    };
    match faces {
        Some(faces) if !faces.is_empty() => faces.iter().map(|f| f.style_name.as_str()).collect(),
        _ => vec!["Regular"],
    }
}

/// The style name to show when the user hasn't picked one.
fn default_style_name(families: &[FamilyInfo], selection: &FontSelection) -> String {
    if let FontSelection::System(name) = selection {
        if let Ok(i) = families.binary_search_by(|f| f.name.as_str().cmp(name.as_str())) {
            if let Some(face) = families[i].default_face() {
                return face.style_name.clone();
            }
        }
    }
    "Regular".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(name: &str) -> FamilyInfo {
        FamilyInfo {
            name: name.into(),
            monospaced: false,
            faces: Vec::new(),
        }
    }

    #[test]
    fn list_starts_with_the_two_built_in_rows() {
        let f = [family("Arial"), family("Fira Code")];
        assert_eq!(row_count(&f), 4);
        assert_eq!(row_label(&f, 0), "Default");
        assert_eq!(row_label(&f, 1), "Monospace (built-in)");
        assert_eq!(row_label(&f, 2), "Arial");
        assert_eq!(
            row_selection(&f, 3),
            FontSelection::System("Fira Code".into())
        );
    }

    #[test]
    fn typing_jumps_to_first_name_that_starts_with_it() {
        let f = [family("Arial"), family("Fira Code")];
        assert_eq!(find_row(&f, "  FI "), Some(3));
        assert_eq!(find_row(&f, "mono"), Some(1));
        assert_eq!(find_row(&f, "zzz"), None);
        assert_eq!(find_row(&f, ""), None);
    }

    #[test]
    fn selected_row_finds_the_picked_font() {
        let f = [family("Arial"), family("Fira Code")];
        assert_eq!(selected_row(&f, &FontSelection::Default), Some(0));
        assert_eq!(
            selected_row(&f, &FontSelection::System("Arial".into())),
            Some(2)
        );
        assert_eq!(
            selected_row(&f, &FontSelection::System("Nope".into())),
            None
        );
    }

    #[test]
    fn built_in_fonts_only_have_regular() {
        let f = [family("Arial")];
        assert_eq!(style_names(&f, &FontSelection::Default), vec!["Regular"]);
        assert_eq!(
            style_names(&f, &FontSelection::System("Arial".into())),
            vec!["Regular"]
        );
    }

    #[test]
    fn open_dialog_survives_a_frame_with_no_fonts() {
        let ctx = egui::Context::default();
        let mut dialog = FontDialog::new();
        dialog.open(FontChoice::default());
        let mut output = ctx.run_ui(Default::default(), |ctx| {
            assert!(dialog.show(ctx).is_none());
        });
        output.textures_delta.clear();
        assert!(dialog.is_open());
    }
}
