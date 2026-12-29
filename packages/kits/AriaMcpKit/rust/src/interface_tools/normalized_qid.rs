//! `normalized_qid`: a trimmed Q-ID, absent when blank.

// pub(crate): shared by both routes for consistent QID normalisation.
pub(crate) fn normalized_qid(qid: Option<&str>) -> Option<String> {
    qid.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}
