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
    pub selection: FontSelection,

    pub size_pt: Option<u16>,
}
