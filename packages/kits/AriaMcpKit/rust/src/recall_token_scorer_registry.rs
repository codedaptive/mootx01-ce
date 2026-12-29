//! The per-estate token scorer registry: one process-wide slot map, keyed by estate handle.

mod activate;
mod deactivate;
mod locked;
mod scorer;

pub use activate::activate;
pub use deactivate::deactivate;
use locked::locked;
pub use scorer::scorer;
