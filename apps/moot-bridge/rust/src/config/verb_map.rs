use super::ResultFormat;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Maps the bridge's two verbs (write, query) onto one backend's MCP tool names,
/// argument keys, and the constant write-context that backend requires.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct VerbMap {
    /// This server's "store an entry" tool (write-classified).
    pub write: String,
    /// This server's "search/recall" tool (query-classified).
    pub query: String,
    /// The argument key under which `write` receives the entry content.
    #[serde(rename = "contentArg", default = "default_content_arg")]
    pub content_arg: String,
    /// The argument key under which `query` receives the search text.
    #[serde(rename = "queryArg", default = "default_query_arg")]
    pub query_arg: String,
    /// Constant arguments every write call sends in addition to the content. For
    /// mootx01, `location` is the required placement key, and `wing` is an optional key
    /// that `moot_file_memory` also accepts; the default sends both. MemPalace takes
    /// `wing`+`room`. A map covers each backend without a per-server special case.
    #[serde(rename = "constantArgs", default = "default_constant_args")]
    pub constant_args: BTreeMap<String, String>,
    /// How this server encodes its tool results. The B-6 write confirmation reads it
    /// when this server is the secondary: `kind`, and `idKey` when set. `contentKey`
    /// describes query replies, which the bridge relays and never parses.
    #[serde(rename = "resultFormat", default)]
    pub result_format: ResultFormat,
    /// The argument key under which `write` requires a one-sentence subject, or
    /// `None` when the write tool takes none. mootx01's `moot_file_memory`
    /// requires `subject` (at most 120 grapheme clusters) and refuses a call
    /// without it, so a mirrored write from a server that has no subject notion
    /// must carry one the bridge derives from the content (its first line, cut
    /// to 120 Unicode scalars, which stays within that limit).
    /// MemPalace's `mempalace_add_drawer` takes none. Default: `None`.
    #[serde(rename = "subjectArg", default)]
    pub subject_arg: Option<String>,
}

fn default_content_arg() -> String {
    "content".to_string()
}
fn default_query_arg() -> String {
    "query".to_string()
}
fn default_constant_args() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    m.insert("wing".to_string(), "bridge".to_string());
    m.insert("location".to_string(), "mirror".to_string());
    m
}
