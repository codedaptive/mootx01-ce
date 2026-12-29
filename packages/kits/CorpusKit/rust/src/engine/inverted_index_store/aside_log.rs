use crate::KeywordPostingsChange;

pub(crate) struct AsideLog {
    pub(super) token: u64,
    pub(super) bytes: u64,
    pub(super) changes: Option<Vec<KeywordPostingsChange>>,
}
