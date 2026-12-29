// codechi:test zut
pub(super) struct Skipping<T> {
    pub(super) base: T,
    pub(super) ids: &'static [&'static str],
}
