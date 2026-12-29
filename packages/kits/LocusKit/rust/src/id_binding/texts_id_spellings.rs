use super::text_id_spellings;

/// The union of [`text_id_spellings`] over `texts`, first-seen order, without
/// repeats.
pub fn texts_id_spellings<S: AsRef<str>>(texts: &[S]) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for text in texts {
        for spelling in text_id_spellings(text.as_ref()) {
            if seen.insert(spelling.clone()) {
                out.push(spelling);
            }
        }
    }
    out
}
