use genius_locus_kit::estate_format::EstateFormatVersion;

/// The source formats of the hops this build compiles, one per enabled `migration-v1-N-to-v1-M` feature.
pub fn compiled_hops() -> Vec<EstateFormatVersion> {
    let mut hops = Vec::new();
    if cfg!(feature = "migration-v1-0-to-v1-1") { hops.push(EstateFormatVersion::V1_0); }
    if cfg!(feature = "migration-v1-4-to-v1-5") { hops.push(EstateFormatVersion::V1_4); }
    if cfg!(feature = "migration-v1-5-to-v1-6") { hops.push(EstateFormatVersion::V1_5); }
    if cfg!(feature = "migration-v1-6-to-v1-7") { hops.push(EstateFormatVersion::V1_6); }
    if cfg!(feature = "migration-v1-7-to-v1-8") { hops.push(EstateFormatVersion::V1_7); }
    if cfg!(feature = "migration-v1-8-to-v1-9") { hops.push(EstateFormatVersion::V1_8); }
    if cfg!(feature = "migration-v1-9-to-v1-10") { hops.push(EstateFormatVersion::V1_9); }
    if cfg!(feature = "migration-v1-10-to-v1-11") { hops.push(EstateFormatVersion::V1_10); }
    if cfg!(feature = "migration-v1-11-to-v1-12") { hops.push(EstateFormatVersion::V1_11); }
    if cfg!(feature = "migration-v1-12-to-v1-13") { hops.push(EstateFormatVersion::V1_12); }
    if cfg!(feature = "migration-v1-13-to-v1-14") { hops.push(EstateFormatVersion::V1_13); }
    if cfg!(feature = "migration-v1-14-to-v1-15") { hops.push(EstateFormatVersion::V1_14); }
    if cfg!(feature = "migration-v1-15-to-v1-16") { hops.push(EstateFormatVersion::V1_15); }
    if cfg!(feature = "migration-v1-16-to-v1-17") { hops.push(EstateFormatVersion::V1_16); }
    if cfg!(feature = "migration-v1-17-to-v1-18") { hops.push(EstateFormatVersion::V1_17); }
    if cfg!(feature = "migration-v1-18-to-v1-19") { hops.push(EstateFormatVersion::V1_18); }
    hops
}
