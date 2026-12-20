# egui-font-dialog

A font picker dialog for egui. It scans system fonts in the background, lets
users choose a system family and optional point size, and installs selected
fonts for previews and application text.

## Install

```toml
[dependencies]
egui-font-dialog = "0.1.2"
```

## Use the picker

Keep a `FontDialog` and the selected `FontChoice` in your app state. Open the
dialog in response to a user action, render it each frame, then use
`font_id` to get an egui font for your text:

```rust
use egui_font_dialog::{FontChoice, FontDialog, FontSelection};

#[derive(Default)]
struct MyApp {
    font_dialog: FontDialog,
    font_choice: FontChoice,
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::CentralPanel::default().show(ui, |ui| {
            if ui.button("Choose font…").clicked() {
                self.font_dialog.open(self.font_choice.clone());
            }

            let fallback = egui::TextStyle::Body.resolve(ui.style());
            let font = self.font_dialog.font_id(&ctx, &self.font_choice, fallback);
            ui.label(egui::RichText::new("Preview this text").font(font));
        });

        if let Some(choice) = self.font_dialog.show(&ctx) {
            self.font_choice = choice;
        }
    }
}
```

`FontChoice::default()` selects egui's default proportional family and size.
Selections can also be inspected or constructed with `FontSelection::Default`,
`FontSelection::Monospace`, or `FontSelection::System("Family Name".into())`.
Set `FontChoice::size_pt` to `Some(16)` to request a custom point size.

## Reuse the system font catalog

The dialog starts one asynchronous system-font scan and uses the resulting
catalog internally. Applications can use the same catalog to list fonts or
load font data; repeated calls do not start additional scans:

```rust
if let Some(catalog) = self.font_dialog.catalog(&ctx) {
    for family in catalog.families() {
        ui.label(&family.name);
    }
} else {
    ui.spinner(); // The initial background scan is still running.
}
```

`catalog` returns `Option<Arc<FontCatalog>>`: it is `None` until the scan
finishes, then returns a shared handle to the catalog.

## Replacing egui fonts

If your app calls `ctx.set_fonts(...)`, egui forgets fonts previously installed
by the dialog for previews. Call `fonts_were_replaced` immediately after
`set_fonts` so the dialog can install preview fonts again:

```rust
ctx.set_fonts(font_definitions);
self.font_dialog.fonts_were_replaced();
```

## Run the demo

```sh
cargo run --example demo
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
