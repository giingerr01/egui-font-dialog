use crate::{FontCatalog, FontChoice, FontInstaller, FontSelection};
use std::sync::{Arc, mpsc};

mod columns;
mod rows;
mod widgets;

pub(crate) use rows::{
    MAX_SIZE, MIN_SIZE, SIZES, default_style_name, find_row, row_count, row_label, row_selection,
    selected_row, selection_label, style_names,
};
pub(crate) use widgets::{border_frame, bordered_edit};

const DEFAULT_LABEL: &str = "Default";
const MONOSPACE_LABEL: &str = "Monospace (built-in)";

// Window sizes.
pub(crate) const DEFAULT_W: f32 = 520.0;
pub(crate) const DEFAULT_H: f32 = 340.0;
pub(crate) const MIN_W: f32 = 260.0;
pub(crate) const MIN_H: f32 = 170.0;
pub(crate) const WINDOW_MARGIN: i8 = 5; // space between the window edge and the content

// Space taken by things that are not the lists. The lists get the rest.
pub(crate) const HEADER_H: f32 = 64.0; // "Font:" label + text box above each list
pub(crate) const FOOTER_H: f32 = 150.0; // sample box + OK / Cancel row
pub(crate) const MIN_LIST_H: f32 = 80.0;
pub(crate) const SAMPLE_H: f32 = 64.0;

// Border drawn around lists and the sample box.
pub(crate) const PAD: i8 = 2; // space between the border and what is inside
pub(crate) const EXTRA: f32 = 2.0 * (PAD as f32 + 1.0); // padding on both sides + 1px line each side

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
    pub(crate) draft: FontChoice,
    /// The text inside the Font box.
    pub(crate) font_text: String,
    /// The text inside the Size box.
    pub(crate) size_text: String,
    /// When true, the Font list scrolls to the picked font on the next draw.
    pub(crate) reveal: bool,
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
        let style = ctx.style_of(ctx.theme());

        egui::Window::new("Choose font")
            .open(&mut window_open)
            .collapsible(false)
            .resizable(true)
            .default_size([DEFAULT_W, DEFAULT_H])
            .min_size([MIN_W, MIN_H])
            .frame(egui::Frame::window(&style).inner_margin(egui::Margin::same(WINDOW_MARGIN)))
            .show(ctx, |ui| {
                // More space between things.
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);

                match &catalog {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Reading system fonts…");
                        });
                    }
                    Some(catalog) => {
                        let families = catalog.families();
                        let gap = ui.spacing().item_spacing.x;
                        let usable = (ui.available_width() - 2.0 * gap).max(MIN_W - 40.0);
                        let font_w = usable * 0.50;
                        let style_w = usable * 0.30;
                        let size_w = usable - font_w - style_w;
                        let list_h = (ui.available_height() - HEADER_H - FOOTER_H).max(MIN_LIST_H);

                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(font_w);
                                self.font_column(ui, families, font_w, list_h);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(style_w);
                                self.style_column(ui, families, style_w, list_h);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(size_w);
                                self.size_column(ui, size_w, list_h);
                            });
                        });
                    }
                }

                let draft = self.draft.clone();
                let font = self.resolved_font_id(
                    ctx,
                    &draft,
                    catalog.as_deref(),
                    egui::FontId::proportional(14.0),
                );
                border_frame(ui).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_height(SAMPLE_H);
                    egui::ScrollArea::vertical()
                        .id_salt("sample")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.label(draft.rich_text(
                                "The quick brown fox jumps over the lazy dog 0123456789",
                                font,
                            ));
                        });
                });

                // ui.add_space(4.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                    if ui.button("OK").clicked() {
                        result = Some(self.draft.clone());
                    }
                });
            });

        if result.is_some() || close || !window_open {
            self.open = false;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
