use serde::{Deserialize, Serialize};

/// Which entry of a span encoder a text goes through: `query` adds the model's
/// query prefix, `span` its document prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HostedTextKind {
    Query,
    Span,
}
