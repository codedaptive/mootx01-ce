use genius_locus_kit::estate_format::EstateFormatVersion;

const HOP_SOURCES: [EstateFormatVersion; 16] = [
    EstateFormatVersion::V1_0,
    EstateFormatVersion::V1_4,
    EstateFormatVersion::V1_5,
    EstateFormatVersion::V1_6,
    EstateFormatVersion::V1_7,
    EstateFormatVersion::V1_8,
    EstateFormatVersion::V1_9,
    EstateFormatVersion::V1_10,
    EstateFormatVersion::V1_11,
    EstateFormatVersion::V1_12,
    EstateFormatVersion::V1_13,
    EstateFormatVersion::V1_14,
    EstateFormatVersion::V1_15,
    EstateFormatVersion::V1_16,
    EstateFormatVersion::V1_17,
    EstateFormatVersion::V1_18,
];

/// Whether the compiled hops carry every estate from `floor` to the current
/// format: true when every known hop whose source format is at or above
/// `floor` is in `compiled_hops`; false when there is no floor.
pub fn chain_reaches_current(
    floor: Option<EstateFormatVersion>,
    compiled_hops: &[EstateFormatVersion],
) -> bool {
    floor.is_some_and(|floor| {
        HOP_SOURCES
            .iter()
            .filter(|source| **source >= floor)
            .all(|source| compiled_hops.contains(source))
    })
}

#[cfg(test)]
#[path = "chain_reaches_current_tests.rs"]
mod tests;
