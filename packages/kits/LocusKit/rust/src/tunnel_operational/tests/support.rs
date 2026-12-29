use crate::tunnel::Tunnel;

pub(super) fn t_with(bits: i64) -> Tunnel {
    let mut t = Tunnel::new(
        "t".to_string(),
        "w".to_string(),
        "r".to_string(),
        "w".to_string(),
        "r".to_string(),
        "label".to_string(),
        "u".to_string(),
        0,
    );
    t.operational_bitmap = bits;
    t
}

pub(super) fn p_with(prov_bits: i64) -> Tunnel {
    let mut t = Tunnel::new(
        "p".to_string(),
        "w".to_string(),
        "r".to_string(),
        "w".to_string(),
        "r".to_string(),
        "label".to_string(),
        "u".to_string(),
        0,
    );
    t.provenance_bitmap = prov_bits;
    t
}
