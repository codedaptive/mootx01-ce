use serde::Deserialize;

/// One row of the judge test set. `claim` is a JSON string
/// `{"fields": {...}, "template": "..."}`; `kind` is `true` for a true claim
/// and a distractor's kind otherwise.
#[derive(Deserialize)]
pub struct TestRow {
    pub row_id: String,
    pub text: String,
    pub claim: String,
    pub kind: String,
}
