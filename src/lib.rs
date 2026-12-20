mod catalog;
mod choice;
mod dialog;
mod installer;

pub use catalog::{FaceId, FaceInfo, FamilyInfo, FontBytes, FontCatalog, Slant};
pub use choice::{FontChoice, FontSelection};
pub use dialog::FontDialog;
pub use installer::FontInstaller;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
