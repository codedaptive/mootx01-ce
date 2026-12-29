use super::*;

/// A gate refusal named by its kind and our own slot label, never by a written
/// value (`GateViolation`'s `Display` prints the value).
pub(super) fn refusal_kind(violation: &audit_gate::GateViolation) -> String {
    use audit_gate::GateViolation as V;
    match violation {
        V::UndeclaredField(label) => format!("an undeclared field ({label})"),
        V::IllegalValue(label, _) => format!("an illegal value for field {label}"),
        V::BasisViolation(_) => "the state transition".to_string(),
        V::StateInconsistentWithVerb(_) => "a state the verb does not produce".to_string(),
        V::UnregisteredEventName(_, _) => "an unregistered event name".to_string(),
    }
}
