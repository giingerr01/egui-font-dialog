use crate::{FamilyInfo, FontSelection};

pub(crate) const SIZES: &[u16] = &[8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72];
pub(crate) const MIN_SIZE: u16 = 1;
pub(crate) const MAX_SIZE: u16 = 200;

pub(crate) fn selection_label(selection: &FontSelection) -> &str {
    match selection {
        FontSelection::Default => super::DEFAULT_LABEL,
        FontSelection::Monospace => super::MONOSPACE_LABEL,
        FontSelection::System(name) => name,
    }
}

pub(crate) fn row_count(families: &[FamilyInfo]) -> usize {
    families.len() + 2
}

pub(crate) fn row_label(families: &[FamilyInfo], row: usize) -> &str {
    match row {
        0 => super::DEFAULT_LABEL,
        1 => super::MONOSPACE_LABEL,
        n => &families[n - 2].name,
    }
}

pub(crate) fn row_selection(families: &[FamilyInfo], row: usize) -> FontSelection {
    match row {
        0 => FontSelection::Default,
        1 => FontSelection::Monospace,
        n => FontSelection::System(families[n - 2].name.clone()),
    }
}

pub(crate) fn selected_row(families: &[FamilyInfo], selection: &FontSelection) -> Option<usize> {
    match selection {
        FontSelection::Default => Some(0),
        FontSelection::Monospace => Some(1),
        FontSelection::System(name) => families
            .binary_search_by(|f| f.name.as_str().cmp(name.as_str()))
            .ok()
            .map(|i| i + 2),
    }
}

pub(crate) fn find_row(families: &[FamilyInfo], text: &str) -> Option<usize> {
    let text = text.trim().to_lowercase();
    if text.is_empty() {
        return None;
    }
    (0..row_count(families)).find(|&row| row_label(families, row).to_lowercase().starts_with(&text))
}

pub(crate) fn style_names<'a>(
    families: &'a [FamilyInfo],
    selection: &FontSelection,
) -> Vec<&'a str> {
    let faces = match selection {
        FontSelection::System(name) => families
            .binary_search_by(|f| f.name.as_str().cmp(name.as_str()))
            .ok()
            .map(|i| families[i].face.as_slice()),
        _ => None,
    };
    match faces {
        Some(faces) if !faces.is_empty() => faces.iter().map(|f| f.style_name.as_str()).collect(),
        _ => vec!["Regular"],
    }
}

pub(crate) fn default_style_name(families: &[FamilyInfo], selection: &FontSelection) -> String {
    if let FontSelection::System(name) = selection {
        if let Ok(i) = families.binary_search_by(|f| f.name.as_str().cmp(name.as_str())) {
            if let Some(face) = families[i].default_face() {
                return face.style_name.clone();
            }
        }
    }
    "Regular".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(name: &str) -> FamilyInfo {
        FamilyInfo {
            name: name.into(),
            monospaced: false,
            face: Vec::new(),
        }
    }

    #[test]
    fn list_starts_with_the_two_built_in_rows() {
        let f = [family("Arial"), family("Fira Code")];
        assert_eq!(row_count(&f), 4);
        assert_eq!(row_label(&f, 0), "Default");
        assert_eq!(row_label(&f, 1), "Monospace (built-in)");
        assert_eq!(row_label(&f, 2), "Arial");
        assert_eq!(
            row_selection(&f, 3),
            FontSelection::System("Fira Code".into())
        );
    }

    #[test]
    fn typing_jumps_to_first_name_that_starts_with_it() {
        let f = [family("Arial"), family("Fira Code")];
        assert_eq!(find_row(&f, "  FI "), Some(3));
        assert_eq!(find_row(&f, "mono"), Some(1));
        assert_eq!(find_row(&f, "zzz"), None);
        assert_eq!(find_row(&f, ""), None);
    }

    #[test]
    fn selected_row_finds_the_picked_font() {
        let f = [family("Arial"), family("Fira Code")];
        assert_eq!(selected_row(&f, &FontSelection::Default), Some(0));
        assert_eq!(
            selected_row(&f, &FontSelection::System("Arial".into())),
            Some(2)
        );
        assert_eq!(
            selected_row(&f, &FontSelection::System("Nope".into())),
            None
        );
    }

    #[test]
    fn built_in_fonts_only_have_regular() {
        let f = [family("Arial")];
        assert_eq!(style_names(&f, &FontSelection::Default), vec!["Regular"]);
        assert_eq!(
            style_names(&f, &FontSelection::System("Arial".into())),
            vec!["Regular"]
        );
    }
}
