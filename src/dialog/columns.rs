use super::{
    EXTRA, FontDialog, MAX_SIZE, MIN_SIZE, SIZES, border_frame, bordered_edit, default_style_name,
    find_row, row_count, row_label, row_selection, selected_row, style_names,
};
use crate::FamilyInfo;

impl FontDialog {
    /// The left column: a text box on top and the list of fonts below it.
    ///
    /// Typing in the box jumps the list to the first font that starts with
    /// what you typed. Clicking a font fills the box with its name.
    /// `width` and `height` are the full size of the column's list, border included.
    pub(super) fn font_column(
        &mut self,
        ui: &mut egui::Ui,
        families: &[FamilyInfo],
        width: f32,
        height: f32,
    ) {
        ui.label("Font:");
        let edit = bordered_edit(ui, &mut self.font_text, width);
        if edit.changed() {
            if let Some(row) = find_row(families, &self.font_text) {
                self.draft.selection = row_selection(families, row);
                self.fix_style(families);
                self.reveal = true;
            }
        }

        let selected = selected_row(families, &self.draft.selection);
        let row_h = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
        let row_step = row_h + ui.spacing().item_spacing.y;

        border_frame(ui).show(ui, |ui| {
            ui.set_width(width - EXTRA);
            let mut area = egui::ScrollArea::vertical()
                .id_salt("font_list")
                .auto_shrink([false, false])
                .min_scrolled_height(height - EXTRA)
                .max_height(height - EXTRA);
            if self.reveal {
                if let Some(row) = selected {
                    area = area.vertical_scroll_offset(row as f32 * row_step);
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
        });
    }

    /// The middle column: shows the picked style and lists the styles
    /// that the picked font really has.
    pub(super) fn style_column(
        &mut self,
        ui: &mut egui::Ui,
        families: &[FamilyInfo],
        width: f32,
        height: f32,
    ) {
        let names = style_names(families, &self.draft.selection);
        let current = match &self.draft.style {
            Some(style) => style.clone(),
            None => default_style_name(families, &self.draft.selection),
        };

        ui.label("Font style:");
        let mut shown = current.as_str();
        bordered_edit(ui, &mut shown, width);

        border_frame(ui).show(ui, |ui| {
            ui.set_width(width - EXTRA);
            egui::ScrollArea::vertical()
                .id_salt("style_list")
                .auto_shrink([false, false])
                .min_scrolled_height(height - EXTRA)
                .max_height(height - EXTRA)
                .show(ui, |ui| {
                    for name in names {
                        if ui.selectable_label(name == current, name).clicked() {
                            self.draft.style = (name != "Regular").then(|| name.to_owned());
                        }
                    }
                });
        });
    }

    /// The right column: a text box for any size, and a list of common sizes.
    /// Clearing the box means "use the app's normal size".
    pub(super) fn size_column(&mut self, ui: &mut egui::Ui, width: f32, height: f32) {
        ui.label("Size:");
        let edit = bordered_edit(ui, &mut self.size_text, width);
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

        border_frame(ui).show(ui, |ui| {
            ui.set_width(width - EXTRA);
            egui::ScrollArea::vertical()
                .id_salt("size_list")
                .auto_shrink([false, false])
                .min_scrolled_height(height - EXTRA)
                .max_height(height - EXTRA)
                .show(ui, |ui| {
                    for &size in SIZES {
                        let selected = self.draft.size_pt == Some(size);
                        if ui.selectable_label(selected, size.to_string()).clicked() {
                            self.draft.size_pt = Some(size);
                            self.size_text = size.to_string();
                        }
                    }
                });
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
