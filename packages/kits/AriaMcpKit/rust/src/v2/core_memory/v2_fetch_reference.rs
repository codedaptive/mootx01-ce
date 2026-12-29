use serde::Serialize;

use super::v2_fetch_arguments::V2FetchArguments;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct V2FetchReference { pub tool: &'static str, pub arguments: V2FetchArguments }
