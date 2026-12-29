// `tiered_pair_key`: the case-canonical unordered drawer-pair key.

/// Case-canonical unordered drawer-pair key.
///
/// BOTH ids are lowercased before ordering and joining. Endpoint ids can
/// arrive in either case from different producers, and a case-sensitive key
/// would miss the same pair. Canonicalizing case keeps a tier-1 key built from
/// sweep source_drawer_ids equal to a tier-2/3 key built from hydrated drawer
/// ids, however either surface cased the id.
///
/// Deliberately DISTINCT from the case-sensitive
/// `conflict_projection_sweep::pair_key`: settled-tunnel dedup and
/// accepted-supersession matching depend on that key, so changing it would
/// change them. This key exists only inside tiered reports and their assembly.
pub fn tiered_pair_key(a: &str, b: &str) -> String {
    let la = a.to_lowercase();
    let lb = b.to_lowercase();
    if la < lb {
        format!("{la}||{lb}")
    } else {
        format!("{lb}||{la}")
    }
}
