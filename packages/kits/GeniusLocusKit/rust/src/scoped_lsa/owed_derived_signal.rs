// scoped_lsa/owed_derived_signal.rs — OwedDerivedSignal, one derived signal a tail did not
// publish.

/// One derived signal the tail did not publish: the wing or room it belongs
/// to, the lane (`lsa`, `lexicon` or `topics`) and the cause. A budget
/// refusal carries the builder's reason (`full_vocabulary_matrix_budget`,
/// `budgetExceeded`); a failed build carries the error text. The signal stays
/// owed to its duty, and the rows the caller wrote are unaffected.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OwedDerivedSignal {
    pub scope_id: String,
    pub lane: String,
    pub reason: String,
}
