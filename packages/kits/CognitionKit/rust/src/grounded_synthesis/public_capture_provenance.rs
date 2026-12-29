use locus_kit::provenance::Sensitivity;

/// Public synthesis decides admission from LocusKit's fail-closed decode of
/// the whole provenance word. Only `Normal` and `Elevated` are admitted.
/// Undeclared or out-of-scale sensitivity decodes as `Secret` and is refused.
pub(super) fn public_capture_provenance(provenance: i64) -> bool {
    matches!(
        Sensitivity::from_provenance_fail_closed(provenance),
        Sensitivity::Normal | Sensitivity::Elevated
    )
}
