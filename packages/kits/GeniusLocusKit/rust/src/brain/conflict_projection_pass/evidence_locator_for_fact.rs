// brain/conflict_projection_pass/evidence_locator_for_fact.rs — the evidence
// locator every projected signature carries.

/// The evidence locator every projected signature carries for `fact_id`:
/// `kgfact:<fact id>` — the signature's back-pointer to the KGFact it was
/// projected from.
///
/// One source of truth on purpose. `run_sweep` joins signatures back to
/// their facts through this exact string to read each fact's own adjective
/// sensitivity. If the projection site and the sweep built the format
/// independently and ever drifted, every join would miss — and because an
/// unresolvable sensitivity fails closed, every finding in the estate
/// would silently redact to Secret with no error anywhere. Sharing one
/// function makes that divergence unrepresentable.
pub fn evidence_locator_for_fact(fact_id: &str) -> String {
    format!("kgfact:{fact_id}")
}
