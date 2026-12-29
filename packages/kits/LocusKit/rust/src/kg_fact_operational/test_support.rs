use super::*;

pub(super) fn f_with(bits: i64) -> KGFact {
    let mut f = KGFact::new(
        "f".to_string(),
        "s".to_string(),
        "p".to_string(),
        "o".to_string(),
        "d".to_string(),
        0,
    );
    f.operational_bitmap = bits;
    f
}
