// codechi:test zit
use super::installed_binary;
use std::env::consts::EXE_SUFFIX;
use std::path::{Path, MAIN_SEPARATOR as S};

#[test]
fn installed_binary_cases() {
    let home = ["", "home", "bob"].join(&S.to_string());
    let expected = format!("{home}{S}.mootx01{S}bin{S}mootx01{EXE_SUFFIX}");
    assert_eq!(installed_binary(Path::new(&home)).display().to_string(), expected);
}
