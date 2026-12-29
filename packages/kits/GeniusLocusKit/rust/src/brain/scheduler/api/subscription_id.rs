// brain/scheduler/api/subscription_id.rs — the identifier minted by `subscribe`.

use super::SignalID;

/// Identifier minted by `subscribe`. Same shape and lifecycle as
/// `SignalID`. Distinct type to keep the subscribe/unsubscribe
/// argument-order check at compile time.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SubscriptionID(pub String);

impl SubscriptionID {
    pub fn generate() -> Self {
        SubscriptionID(SignalID::generate().0)
    }
}
