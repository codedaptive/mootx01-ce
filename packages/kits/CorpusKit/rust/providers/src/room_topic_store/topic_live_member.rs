pub(super) struct TopicLiveMember<'a> {
    pub(super) id: &'a str, pub(super) chest_id: &'a str, pub(super) revision: Option<i64>,
    pub(super) digest: Option<&'a str>, pub(super) state: i64, pub(super) tier: i64,
}
