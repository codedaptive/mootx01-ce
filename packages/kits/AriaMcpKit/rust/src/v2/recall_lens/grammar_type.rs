//! The argument grammar of one recall-lens operation: which keys it allows,
//! requires, and decodes as each schema type.
pub(super) struct Grammar {
    pub(super) allowed: &'static [&'static str],
    pub(super) required: &'static [&'static str],
    pub(super) strings: &'static [&'static str],
    pub(super) positive_integers: &'static [&'static str],
    pub(super) uuids: &'static [&'static str],
    pub(super) arrays: &'static [&'static str],
    pub(super) bools: &'static [&'static str],
}
