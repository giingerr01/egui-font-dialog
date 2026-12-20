use crate::{FamilyInfo, FontCatalog, FontChoice, FontInstaller, FontSelection};
use std::sync::{Arc, mpsc};

enum Scan {
    Idle,
    Running(mpsc::Receiver<FontCatalog>),
    Done(Arc<FontCatalog>),
}

pub struct FontDialog {
    open: bool,
    scan: Scan,
    installer: FontInstaller,
    search: String,
    draft: FontChoice,
}

impl Default for FontDialog {
    fn default() -> Self {
        Self {
            open: false,
            scan: Scan::Idle,
            installer: FontInstaller::new(),
            search: String::new(),
            draft: FontChoice::default(),
        }
    }
}

impl FontDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn font_id(
        &mut self,
        ctx: &egui::Context,
        choice: &FontChoice,
        fallback: egui::FontId,
    ) -> egui::FontId {
        let catalog = self.catalog(ctx);
        self.resolved_font_id(ctx, choice, catalog.as_deref(), fallback)
    }

    pub fn open(&mut self, current: FontChoice) {
        self.draft = current;
        self.search.clear();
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
            .default_size([540.0, 100.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Search");
                    ui.text_edit_singleline(&mut self.search);
                });
                ui.add_space(4.0);

                match &catalog {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Reading system fonts…");
                        });
                    }
                    Some(catalog) => {
                        let entries = entries(catalog.families(), &self.search);
                        let row_h = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .max_height(260.0)
                            .show_rows(ui, row_h, entries.len(), |ui, range| {
                                for (label, selection) in &entries[range] {
                                    let selected = &self.draft.selection == selection;
                                    if ui.selectable_label(selected, label).clicked() {
                                        self.draft.selection = selection.clone();
                                    }
                                }
                            });
                    }
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("Size");
                    let mut custom = self.draft.size_pt.is_some();
                    if ui.checkbox(&mut custom, "Custom").changed() {
                        self.draft.size_pt = custom.then_some(14);
                    }
                    if let Some(size) = &mut self.draft.size_pt {
                        ui.add(egui::DragValue::new(size).range(6..=96).suffix(" pt"));
                    }
                });

                ui.add_space(4.0);
                let draft = self.draft.clone();
                let font = self.resolved_font_id(
                    ctx,
                    &draft,
                    catalog.as_deref(),
                    egui::FontId::proportional(14.0),
                );
                ui.label(
                    egui::RichText::new("The quick brown fox jumps over the lazy dog 0123456789")
                        .font(font),
                );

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
}

/// The list rows for a search text: the two built-in choices, then system families.
fn entries(families: &[FamilyInfo], query: &str) -> Vec<(String, FontSelection)> {
    let query = query.trim().to_lowercase();
    let mut rows = vec![
        ("Default".to_owned(), FontSelection::Default),
        ("Monospace (built-in)".to_owned(), FontSelection::Monospace),
    ];
    rows.extend(
        families
            .iter()
            .map(|f| (f.name.clone(), FontSelection::System(f.name.clone()))),
    );
    rows.retain(|(label, _)| query.is_empty() || label.to_lowercase().contains(&query));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(name: &str) -> FamilyInfo {
        FamilyInfo {
            name: name.into(),
            monospaced: false,
            face: Vec::new(),
        }
    }

    #[test]
    fn no_search_lists_everything() {
        let rows = entries(&[family("Arial"), family("Fira Code")], "");
        assert_eq!(rows.len(), 4); // two built-ins + two families
    }

    #[test]
    fn search_ignores_case_and_surrounding_spaces() {
        let rows = entries(&[family("Arial"), family("Fira Code")], "  FIRA ");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1, FontSelection::System("Fira Code".into()));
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
