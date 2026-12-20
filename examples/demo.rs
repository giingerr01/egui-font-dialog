use egui_font_dialog::{FontChoice, FontDialog, FontSelection};

#[derive(Default)]
struct Demo {
    dialog: FontDialog,
    choice: FontChoice,
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("egui-font-dialog demo");
            ui.add_space(8.0);

            if ui.button("Choose font…").clicked() {
                self.dialog.open(self.choice.clone());
            }

            ui.label(match &self.choice.selection {
                FontSelection::Default => "Selected: Default".to_string(),
                FontSelection::Monospace => "Selected: Monospace".to_string(),
                FontSelection::System(name) => format!("Selected: {name}"),
            });
            ui.label(format!("Size: {:?}", self.choice.size_pt));
            ui.separator();

            let base = egui::TextStyle::Body.resolve(ui.style());
            let font = self.dialog.font_id(&ctx, &self.choice, base);
            ui.label(
                egui::RichText::new("Sphinx of black quartz, judge my vow.").font(font.clone()),
            );
            ui.label(egui::RichText::new("0123456789  {}[]<>  ñ é ü ß").font(font));
        });

        if let Some(choice) = self.dialog.show(&ctx) {
            self.choice = choice;
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Font dialog demo",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(Demo::default()))),
    )
}
