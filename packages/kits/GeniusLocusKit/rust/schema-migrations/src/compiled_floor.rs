// The lowest estate format this build's compiled capsules migrate from.

use genius_locus_kit::estate_format::EstateFormatVersion;

/// Returns the lowest estate format version this build can migrate from,
/// or `None` when no historical capsules are compiled.
pub fn compiled_floor() -> Option<EstateFormatVersion> {
    #[cfg(feature = "migration-v1-0-to-v1-1")]
    {
        // Floor covers the 1.0→1.1, 1.4→1.5, 1.5→1.6, 1.6→1.7, 1.7→1.8 and 1.8→1.9 capsules.
        return Some(EstateFormatVersion::V1_0);
    }
    #[cfg(all(
        feature = "migration-v1-4-to-v1-5",
        not(feature = "migration-v1-0-to-v1-1")
    ))]
    {
        // The 1.4→1.5, 1.5→1.6, 1.6→1.7, 1.7→1.8 and 1.8→1.9 capsules are
        // compiled. They serve every stamp from 1.1 up, since nothing separates
        // 1.1, 1.2, 1.3 and 1.4.
        return Some(EstateFormatVersion::V1_1);
    }
    #[cfg(all(
        feature = "migration-v1-5-to-v1-6",
        not(feature = "migration-v1-4-to-v1-5"),
        not(feature = "migration-v1-0-to-v1-1")
    ))]
    {
        // The 1.5→1.6 column-drop, 1.6→1.7 vacuum, 1.7→1.8 seed and 1.8→1.9 seed capsules are compiled.
        return Some(EstateFormatVersion::V1_5);
    }
    #[cfg(all(
        feature = "migration-v1-6-to-v1-7",
        not(feature = "migration-v1-5-to-v1-6"),
        not(feature = "migration-v1-4-to-v1-5"),
        not(feature = "migration-v1-0-to-v1-1")
    ))]
    {
        // The 1.6→1.7 vacuum, 1.7→1.8 seed and 1.8→1.9 seed capsules are compiled.
        return Some(EstateFormatVersion::V1_6);
    }
    #[cfg(all(
        feature = "migration-v1-7-to-v1-8",
        not(feature = "migration-v1-6-to-v1-7"),
        not(feature = "migration-v1-5-to-v1-6"),
        not(feature = "migration-v1-4-to-v1-5"),
        not(feature = "migration-v1-0-to-v1-1")
    ))]
    {
        // The 1.7→1.8 fact-extraction-setting seed and 1.8→1.9 preference-seed capsules are compiled.
        return Some(EstateFormatVersion::V1_7);
    }
    #[cfg(all(
        feature = "migration-v1-8-to-v1-9",
        not(feature = "migration-v1-7-to-v1-8"),
        not(feature = "migration-v1-6-to-v1-7"),
        not(feature = "migration-v1-5-to-v1-6"),
        not(feature = "migration-v1-4-to-v1-5"),
        not(feature = "migration-v1-0-to-v1-1")
    ))]
    {
        // Only the 1.8→1.9 preference-seed capsule is compiled.
        return Some(EstateFormatVersion::V1_8);
    }
    #[cfg(all(
        not(feature = "migration-v1-0-to-v1-1"),
        not(feature = "migration-v1-4-to-v1-5"),
        not(feature = "migration-v1-5-to-v1-6"),
        not(feature = "migration-v1-6-to-v1-7"),
        not(feature = "migration-v1-7-to-v1-8"),
        not(feature = "migration-v1-8-to-v1-9")
    ))]
    {
        if cfg!(feature = "migration-v1-9-to-v1-10") { Some(EstateFormatVersion::V1_9) }
        else if cfg!(feature = "migration-v1-10-to-v1-11") { Some(EstateFormatVersion::V1_10) }
        else if cfg!(feature = "migration-v1-11-to-v1-12") { Some(EstateFormatVersion::V1_11) }
        else if cfg!(feature = "migration-v1-12-to-v1-13") { Some(EstateFormatVersion::V1_12) }
        else if cfg!(feature = "migration-v1-13-to-v1-14") { Some(EstateFormatVersion::V1_13) }
        else if cfg!(feature = "migration-v1-14-to-v1-15") { Some(EstateFormatVersion::V1_14) }
        else if cfg!(feature = "migration-v1-15-to-v1-16") { Some(EstateFormatVersion::V1_15) }
        else if cfg!(feature = "migration-v1-16-to-v1-17") { Some(EstateFormatVersion::V1_16) }
        else if cfg!(feature = "migration-v1-17-to-v1-18") { Some(EstateFormatVersion::V1_17) }
        else if cfg!(feature = "migration-v1-18-to-v1-19") { Some(EstateFormatVersion::V1_18) }
        else { None }
    }
}
