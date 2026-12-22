#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FontSelection {
    // my musicshii's normar font
    //
    #[default]
    Default,

    // egui's default font
    Monospace,

    //fonds installed onthe system
    System(String),
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct FontChoice {
    //the font name and "font" list
    pub selection: FontSelection,

    //the style name like bold or italic (the "font style" list)
    // i ve set None to Regular
    pub style: Option<String>,

    //size in the points (the size list)
    //"None" means use the apps normal size
    pub size_pt: Option<u16>,

    //draw a line through the text (the "strike out" box)
    pub strikeout: bool,

    //
    //draw a underline through the text (the "underline" box)
    pub underline: bool,

    //the text color (the "color" box)
    pub color: Option<egui::Color32>,
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;

    #[test]
    fn choice_survives_a_save_and_load() {
        let choice = FontChoice {
            selection: FontSelection::System("Arial".into()),
            style: Some("Bold".into()),
            size_pt: Some(9),
            strikeout: false,
            underline: true,
            color: Some(egui::Color32::from_rgb(10, 20, 30)),
        };
        let text = toml::to_string(&choice).unwrap();
        println!("{text}");
        let back: FontChoice = toml::from_str(&text).unwrap();
        assert_eq!(back, choice);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let back: FontChoice = toml::from_str("size_pt = 12").unwrap();
        assert_eq!(back.size_pt, Some(12));
        assert_eq!(back.selection, FontSelection::Default);
    }

    #[test]
    fn a_plain_default_choice_also_round_trips() {
        let text = toml::to_string(&FontChoice::default()).unwrap();
        let back: FontChoice = toml::from_str(&text).unwrap();
        assert_eq!(back, FontChoice::default());
    }
}

impl FontChoice {
    // make s a choice for one installed font with everything elese left nomal
    //then it gives back a new 'fontchoice ' as "FontChoice::system("Arial")
    pub fn system(name: impl Into<String>) -> Self {
        Self {
            selection: FontSelection::System(name.into()),
            ..Self::default()
        }
    }

    //then now a peice of text into styled text that follows the choice
    //we give it a the text and FOnt id that is retrive from "FontDialog::font_id" that returns style
    //applied as a whole the strike out and boldness and underline are part of style they are one unit
    //if the strike out or underlin is enabled that mmakes a whole style with boldness
    //using ui.lable() to show it
    pub fn rich_text(&self, text: impl Into<String>, font: egui::FontId) -> egui::RichText {
        let mut rich = egui::RichText::new(text).font(font);
        if self.strikeout {
            rich = rich.strikethrough();
        }
        if self.underline {
            rich = rich.underline();
        }
        if let Some(color) = self.color {
            rich = rich.color(color);
        }
        rich
    }
}
