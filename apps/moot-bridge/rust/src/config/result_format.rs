use serde::Deserialize;

/// How a server encodes the result of a tool call. When the backend is the secondary,
/// the B-6 write confirmation reads `kind`, and `idKey` when set (SPEC § 5 B-6):
/// - `mootText`: a write reply begins `filed memory <UUID>`.
/// - `jsonObjects`: a write reply is one JSON object carried as text. With `idKey`
///   set, that object must hold a non-empty string under `idKey`.
///
/// `contentKey` describes query replies. The bridge relays a query reply verbatim and
/// never parses it, so `contentKey` and the query-reply shape are not read by the bridge.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Default)]
#[serde(tag = "kind")]
pub enum ResultFormat {
    #[serde(rename = "jsonObjects")]
    JsonObjects {
        /// The member of a write reply that holds the id the server assigned to the
        /// entry. The B-6 write confirmation requires it to be a non-empty string when
        /// set. Absent: the write reply alone confirms.
        #[serde(rename = "idKey", default)]
        id_key: Option<String>,
        /// The member that holds the content in a query reply. Not read by the bridge.
        #[serde(rename = "contentKey")]
        content_key: String,
    },
    // Default: mootText, the mootx01 plain-text shape. Its write reply is read as
    // `filed memory <UUID>`.
    #[default]
    #[serde(rename = "mootText")]
    MootText,
}
