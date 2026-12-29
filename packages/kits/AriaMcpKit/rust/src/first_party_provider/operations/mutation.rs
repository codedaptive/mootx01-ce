//! The memory and tunnel mutations.

mod is_user_decision;
mod run;

pub(in crate::first_party_provider) use is_user_decision::is_user_decision;
pub(super) use run::run;
