use std::collections::BTreeMap;

//one family font found on the system
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyInfo {
    pub name: String,

    //true if any face of the the family is monospace-d
    pub monospaced: bool,
}

//the raw data of one font face, ready to hand to egui
pub struct FontBytes {
    pub bytes: Vec<u8>,
    // index inside a font collections .ttc; 0 for normal files
    pub index: u32,
}

pub struct FontCatalog {
    db: fontdb::Database,
    families: Vec<FamilyInfo>,
}

impl FontCatalog {
    pub fn scan() -> Self {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        Self::from_database(db)
    }

    pub fn from_database(db: fontdb::Database) -> Self {
        let mut by_name: BTreeMap<String, bool> = BTreeMap::new();
        for face in db.faces() {
            if let Some((name, _language)) = face.families.first() {
                *by_name.entry(name.clone()).or_insert(false) |= face.monospaced;
            }
        }
        let families = by_name
            .into_iter()
            .map(|(name, monospaced)| FamilyInfo { name, monospaced })
            .collect();
        Self { db, families }
    }

    pub fn families(&self) -> &[FamilyInfo] {
        &self.families
    }

    pub fn load(&self, family: &str) -> Option<FontBytes> {
        let id = self.db.query(&fontdb::Query {
            families: &[fontdb::Family::Name(family)],
            weight: fontdb::Weight::NORMAL,
            stretch: fontdb::Stretch::Normal,
            style: fontdb::Style::Normal,
        })?;
        self.db.with_face_data(id, |data, index| FontBytes {
            bytes: data.to_vec(),
            index,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_does_not_panic_and_is_sorted() {
        let catalog = FontCatalog::scan();
        let names: Vec<_> = catalog.families().iter().map(|f| &f.name).collect();
        let mut sorted = names.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(names, sorted); // sorted and unique
    }

    #[test]
    fn unknown_family_gives_none() {
        let catalog = FontCatalog::from_database(fontdb::Database::new());
        assert!(catalog.load("no-such-font-family").is_none());
        assert!(catalog.families().is_empty());
    }
}
