/// Confirmation axis — review status. Lives in bits 18–23 of
/// `provenance` (6 bits per cookbook §2.5).
///
/// Contested, Superseded and Tombstoned are not confirmation values. They live
/// in the adjective bitmap's State field, not on this axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Confirmation {
    Unconfirmed = 0,
    UserConfirmed = 1,
    AutomatedConfirmed = 2,
    PeerConfirmed = 3,      // Cross-estate confirmation.
    ActuatorConfirmed = 4,
                            // raws 5–63 reserved
}
