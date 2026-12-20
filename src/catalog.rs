use std::collections::BTreeMap;

//opaque hand to one fond face one file style in the system databaese
//wrap them in fontdb::ID do we dont have to depend on font db

#[derive(Clone, Debug, Copy, PartialEq, Eq, Hash)]
pub struct FaceId(fontdb::ID);

#[derive(Clone, Debug, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Slant {
    Normal,
    Italic,
    Oblique,
}

//One style of a family Bold italic one worw int he font style list
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceInfo {
    pub id: FaceId,
    // this is to display the style list: soemting lke regular bold or light italic
    pub style_name: String,
    // Css type of font weight values like 400 or 600
    // in u16 for integers here
    pub weight: u16,
    pub slant: Slant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyInfo {
    pub name: String,

    //fire it back true if  any face of the family is monospaced {
    pub monospaced: bool,

    // every style of the family sorted by weight
    pub face: Vec<FaceInfo>,
}

// here this is a default face or font when user hasnt set any custom font
impl FamilyInfo {
    pub fn default_face(&self) -> Option<&FaceInfo> {
        self.face
            .iter()
            .find(|f| f.weight == 400 && f.slant == Slant::Normal)
            .or_else(|| self.face.first())
    }
}

//raw data of the one face ot give tit ot egui
pub struct FontBytes {
    pub bytes: Vec<u8>,
    // ndex inside a font collections .ttc 0 for normal files
    //
    pub index: u32,
}

pub struct FontCatalog {
    db: fontdb::Database,
    families: Vec<FamilyInfo>,
}

impl FontCatalog {
    // reads every font installed on the system and buildscatalog
    // as fontdb search system its slow so we are doing it in background thread
    // and after finising it returns the well made catalogue called as FontCatalog
    pub fn scan() -> Self {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        Self::from_database(db)
    }

    pub fn find_family(&self, name: &str) -> Option<&FamilyInfo> {
        self.families
            .binary_search_by(|f| f.name.as_str().cmp(name))
            .ok()
            .map(|i| &self.families[i])
    }

    // builds a catalogue from any fontdb::Database, then grouped them by
    // their first families name collections
    // their styles adn returns the catalogue with families sorted by names
    pub fn from_database(db: fontdb::Database) -> Self {
        let mut by_name: BTreeMap<String, FamilyInfo> = BTreeMap::new();

        for face in db.faces() {
            let Some((name, _language)) = face.families.first() else {
                continue;
            };

            let family = by_name.entry(name.clone()).or_insert_with(|| FamilyInfo {
                name: name.clone(),
                monospaced: false,
                face: Vec::new(),
            });
            family.monospaced |= face.monospaced;

            let slant = match face.style {
                fontdb::Style::Normal => Slant::Normal,
                fontdb::Style::Italic => Slant::Italic,
                fontdb::Style::Oblique => Slant::Oblique,
            };

            family.face.push(FaceInfo {
                id: FaceId(face.id),
                style_name: style_name(face.weight.0, slant),
                weight: face.weight.0,
                slant,
            });
        }

        let families = by_name
            .into_values()
            .map(|mut family| {
                family.face.sort_by_key(|f| (f.weight, f.slant));
                family.face.dedup_by(|a, b| a.style_name == b.style_name);
                family
            })
            .collect();
        Self { db, families }
    }

    // no duplicate chekc f
    // families name
    pub fn families(&self) -> &[FamilyInfo] {
        &self.families
    }

    // loads the regular font of the familiy by name the old behaviour
    // returns none if the family doesnt exists or can be read
    pub fn load(&self, family: &str) -> Option<FontBytes> {
        let id = self.db.query(&fontdb::Query {
            families: &[fontdb::Family::Name(family)],
            weight: fontdb::Weight::NORMAL,
            stretch: fontdb::Stretch::Normal,
            style: fontdb::Style::Normal,
        })?;
        self.load_face(FaceId(id))
    }

    // loads a specific style of a family by its style name
    // none means regular and an unknown style gives none
    pub fn load_style(&self, family: &str, style: Option<&str>) -> Option<FontBytes> {
        let info = self.find_family(family)?;
        let face = style
            .and_then(|s| info.face.iter().find(|f| f.style_name == s))
            .or_else(|| info.default_face())?;
        self.load_face(face.id)
    }

    //loads oen specific face (theis is waht the style list will be useing to list)
    //returns its bytes and collection index "none" if  the face is gone
    pub fn load_face(&self, id: FaceId) -> Option<FontBytes> {
        self.db.with_face_data(id.0, |data, index| FontBytes {
            bytes: data.to_vec(),
            index,
        })
    }
}

fn style_name(weight: u16, slant: Slant) -> String {
    let weight_name = match (weight + 50) / 100 {
        0 | 1 => "Thin",
        2 => "Extra Light",
        3 => "Light",
        4 => "",
        5 => "Medium",
        6 => "Semibold",
        7 => "Bold",
        8 => "Extra Bold",
        _ => "Black",
    };

    let slant_name = match slant {
        Slant::Normal => "",
        Slant::Italic => "Italic",
        Slant::Oblique => "Oblique",
    };

    match (weight_name, slant_name) {
        ("", "") => "Regular".to_owned(),
        ("", s) => s.to_owned(),
        (w, "") => w.to_owned(),
        (w, s) => format!("{w} {s}"),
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

    #[test]
    fn style_names_match_windows() {
        assert_eq!(style_name(400, Slant::Normal), "Regular");
        assert_eq!(style_name(400, Slant::Italic), "Italic");
        assert_eq!(style_name(700, Slant::Normal), "Bold");
        assert_eq!(style_name(700, Slant::Oblique), "Bold Oblique");
        assert_eq!(style_name(300, Slant::Italic), "Light Italic");
    }

    #[test]
    fn every_scanned_family_has_a_default_face() {
        let catalog = FontCatalog::scan();
        for family in catalog.families() {
            assert!(
                family.default_face().is_some(),
                "{} has no faces",
                family.name
            );
        }
    }
}
