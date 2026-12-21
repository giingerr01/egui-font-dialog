use super::PAD;

/// An empty box with a thin outline and some space inside.
/// Put a list (or the sample text) inside it to give it a border.
pub(crate) fn border_frame(ui: &egui::Ui) -> egui::Frame {
    egui::Frame::new()
        .stroke(border_stroke(ui))
        .inner_margin(egui::Margin::same(PAD))
        .corner_radius(egui::CornerRadius::same(2))
}

pub(crate) fn border_stroke(ui: &egui::Ui) -> egui::Stroke {
    let text = ui.visuals().widgets.noninteractive.fg_stroke.color;
    egui::Stroke::new(1.0, text.gamma_multiply(0.4))
}

/// A one-line text box that always shows its outline
/// (egui normally hides it until you hover or click).
/// Gives back the box's `Response`, so you can ask `.changed()`.
pub(crate) fn bordered_edit(
    ui: &mut egui::Ui,
    text: &mut dyn egui::TextBuffer,
    width: f32,
) -> egui::Response {
    let stroke = border_stroke(ui);
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.bg_stroke = stroke;
        ui.visuals_mut().widgets.hovered.bg_stroke = stroke;
        ui.add(
            egui::TextEdit::singleline(text)
                .desired_width(width)
                .margin(egui::Margin::symmetric(6, 4)),
        )
    })
    .inner
}
