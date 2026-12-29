/// Whether the lattice classifier writes its diagnostics to stderr: only when
/// `MOOT_LATTICE_CLASSIFIER_DIAGNOSTICS` is set.
pub(crate) fn diagnostics_enabled() -> bool {
    std::env::var_os("MOOT_LATTICE_CLASSIFIER_DIAGNOSTICS").is_some()
}
