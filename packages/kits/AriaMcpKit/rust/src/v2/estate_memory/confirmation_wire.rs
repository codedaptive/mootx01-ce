//! The wire spelling of a memory's confirmation.

/// A confirmation as Swift spells it (`String(describing:)` of LocusKit's
/// `Confirmation`): the case name, camel case.
pub(super) fn confirmation_wire(value: locus_kit::provenance::Confirmation) -> &'static str {
    use locus_kit::provenance::Confirmation;
    match value {
        Confirmation::Unconfirmed => "unconfirmed",
        Confirmation::UserConfirmed => "userConfirmed",
        Confirmation::AutomatedConfirmed => "automatedConfirmed",
        Confirmation::PeerConfirmed => "peerConfirmed",
        Confirmation::ActuatorConfirmed => "actuatorConfirmed",
    }
}
