// `ordered_pair`: orders an endpoint pair to match `tiered_pair_key`.

/// Order an endpoint pair to match `tiered_pair_key`'s canonical
/// ordering: case-insensitively smaller first; ties (ids differing
/// only by case) fall back to the raw comparison so the order is still
/// total and deterministic.
pub fn ordered_pair(x: &str, y: &str) -> (String, String) {
    let lx = x.to_lowercase();
    let ly = y.to_lowercase();
    if lx == ly {
        if x <= y {
            (x.to_string(), y.to_string())
        } else {
            (y.to_string(), x.to_string())
        }
    } else if lx < ly {
        (x.to_string(), y.to_string())
    } else {
        (y.to_string(), x.to_string())
    }
}
