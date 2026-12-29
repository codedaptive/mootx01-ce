// signal_read/signal_underlying.rs — wraps an inner error as `SignalReadError::Underlying`.

use super::SignalReadError;

/// `error` as a signal read failure whose reason is the error's display text.
pub(crate) fn signal_underlying(error: impl std::fmt::Display) -> SignalReadError {
    SignalReadError::Underlying(error.to_string())
}
