use std::time::Duration;

/// How long an exchange waits past the request's deadline for the engine's
/// typed timeout before the child is given up on.
pub const EXCHANGE_GRACE: Duration = Duration::from_secs(10);
