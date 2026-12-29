// brain/review_queue/model_family.rs — the model family of an endorser id.

/// Model family of an endorser id: the prefix before the first '-' or
/// ':' (whichever comes first); the whole id when neither separator
/// appears.
pub fn model_family(endorser_id: &str) -> &str {
    match endorser_id.find(['-', ':']) {
        Some(i) => &endorser_id[..i],
        None => endorser_id,
    }
}
