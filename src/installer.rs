use crate::FontCatalog;
use std::collections::HashMap;

#[derive(Default)]
pub struct FontInstaller {
    added: HashMap<String, u64>,
}

impl FontInstaller {
    //makes a new empty installer
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears the tracked fonts so they can be installed into new font definitions.
    pub fn reset(&mut self) {
        self.added.clear();
    }

    pub fn family(
        &mut self,
        ctx: &egui::Context,
        catalog: &FontCatalog,
        name: &str,
        style: Option<&str>,
    ) -> Option<egui::FontFamily> {
        let key = key(name, style);
        match self.added.get(&key) {
            // once this font before if ready give it to next frame has started
            Some(&frame) => (ctx.cumulative_pass_nr() > frame)
                .then(|| egui::FontFamily::Name(key.as_str().into())),
            // first timeload the font file and give it to egui
            None => {
                let font = catalog.load_style(name, style)?;
                let mut data = egui::FontData::from_owned(font.bytes);
                data.index = font.index;
                ctx.add_font(egui::epaint::text::FontInsert::new(
                    &key,
                    data,
                    vec![egui::epaint::text::InsertFontFamily {
                        family: egui::FontFamily::Name(key.as_str().into()),
                        priority: egui::epaint::text::FontPriority::Highest,
                    }],
                ));
                self.added.insert(key, ctx.cumulative_pass_nr());
                ctx.request_repaint();
                None
            }
        }
    }
}

//make the unuixqe label for one font + style like arial
//no styles means regular, so "None" and "Some("Regular") give teh same label
fn key(name: &str, style: Option<&str>) -> String {
    format!("{name} | {}", style.unwrap_or("Regular"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_family_is_none_and_not_remembered() {
        let ctx = egui::Context::default();
        let catalog = FontCatalog::from_database(fontdb::Database::new());
        let mut installer = FontInstaller::new();
        assert!(installer.family(&ctx, &catalog, "nope", None).is_none());
        assert!(installer.added.is_empty());
    }

    #[test]
    fn reset_forgets_installed_families() {
        let mut installer = FontInstaller::new();
        installer.added.insert("Example".into(), 1);

        installer.reset();

        assert!(installer.added.is_empty());
    }
}
