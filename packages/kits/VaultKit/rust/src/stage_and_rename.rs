//! The exchange adapter's no-follow staged write (VAULTKIT_SPEC B-11a).

mod stage_options;
mod staged_write;

pub(crate) use stage_options::stage_options;
pub(crate) use staged_write::stage_and_rename;
