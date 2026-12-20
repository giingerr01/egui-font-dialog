use crate::FontCatalog;
use std::collections::HashMap;

#[derive(Default)]
pub struct FontInstaller {
    added: HashMap<String, u64>,
}

impl FontInstaller {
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
    ) -> Option<egui::FontFamily> {
        match self.added.get(name) {
            Some(&pass) => {
                (ctx.cumulative_pass_nr() > pass).then(|| egui::FontFamily::Name(name.into()))
            }
            None => {
                let font = catalog.load(name)?;
                let mut data = egui::FontData::from_owned(font.bytes);
                data.index = font.index;
                ctx.add_font(egui::epaint::text::FontInsert::new(
                    name,
                    data,
                    vec![egui::epaint::text::InsertFontFamily {
                        family: egui::FontFamily::Name(name.into()),
                        priority: egui::epaint::text::FontPriority::Highest,
                    }],
                ));
                self.added.insert(name.to_owned(), ctx.cumulative_pass_nr());
                ctx.request_repaint();
                None
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_family_is_none_and_not_remembered() {
        let ctx = egui::Context::default();
        let catalog = FontCatalog::from_database(fontdb::Database::new());
        let mut installer = FontInstaller::new();
        assert!(installer.family(&ctx, &catalog, "nope").is_none());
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
