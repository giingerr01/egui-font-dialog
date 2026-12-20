use super::PAD;

/// An empty box with a thin outline and some space inside.
/// Put a list (or the sample text) inside it to give it a border.
pub(crate) fn border_frame(ui: &egui::Ui) -> egui::Frame {
    egui::Frame::new()
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .inner_margin(egui::Margin::same(PAD))
        .corner_radius(egui::CornerRadius::same(2))
}

/// A one-line text box that always shows its outline
/// (egui normally hides it until you hover or click).
/// Gives back the box's `Response`, so you can ask `.changed()`.
pub(crate) fn bordered_edit(
    ui: &mut egui::Ui,
    text: &mut dyn egui::TextBuffer,
    width: f32,
) -> egui::Response {
    ui.scope(|ui| {
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.visuals_mut().widgets.inactive.bg_stroke = stroke;
        ui.add(
            egui::TextEdit::singleline(text)
                .desired_width(width)
                .margin(egui::Margin::symmetric(6, 4)),
        )
    })
    .inner
}
