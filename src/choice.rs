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
}
