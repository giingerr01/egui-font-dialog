#[derive(Clone, Debug, Default, PartialEq, Eq)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_choice_is_plain() {
        let choice = FontChoice::default();
        assert_eq!(choice.selection, FontSelection::Default);
        assert_eq!(choice.style, None);
        assert_eq!(choice.size_pt, None);
        assert!(!choice.strikeout);
        assert!(!choice.underline);
        assert_eq!(choice.color, None);
    }

    #[test]
    fn system_keeps_the_name_and_leaves_the_rest_plain() {
        let choice = FontChoice::system("Arial");
        assert_eq!(choice.selection, FontSelection::System("Arial".into()));
        assert_eq!(choice.style, None);
        assert!(!choice.underline);
    }
}
