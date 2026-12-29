//! `impl Call`: the refusal envelope an operation answers with.

use serde_json::Value;

use super::super::refusal::refusal;
use super::Call;

impl Call<'_> {
    /// Visible to the whole provider module, where `Call` is: the operations
    /// answer their refusals through it.
    pub(in crate::first_party_provider) fn refusal(&self, code: &str, message: &str) -> Value {
        refusal(self.name, &self.meta, code, message)
    }
}
