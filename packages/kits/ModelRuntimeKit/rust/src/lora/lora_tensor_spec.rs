use serde_json::Value;
use crate::json_integer_literal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoraTensorSpec { pub name: String, pub shape: Vec<usize>, pub dtype: String }

impl LoraTensorSpec {
    pub(super) fn shape_from_json(value: Option<&Value>) -> Option<Vec<usize>> {
        value?.as_array()?.iter()
            .map(|dimension| usize::try_from(json_integer_literal(Some(dimension))?).ok())
            .collect()
    }
}
