//! Accessors and the compact dump of the JSON value tree.

use super::j::J;

impl J {
    pub(super) fn get(&self, key: &str) -> Option<&J> {
        if let J::Object(p) = self {
            p.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }
    pub(super) fn array(&self) -> Option<&[J]> {
        if let J::Array(a) = self {
            Some(a)
        } else {
            None
        }
    }
    pub(super) fn string(&self) -> Option<&str> {
        if let J::String(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub(super) fn dump(&self) -> String {
        match self {
            J::Object(p) => format!(
                "{{{}}}",
                p.iter()
                    .map(|(k, v)| format!("{}:{}", serde_json::to_string(k).unwrap(), v.dump()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            J::Array(a) => format!("[{}]", a.iter().map(J::dump).collect::<Vec<_>>().join(",")),
            J::String(s) => serde_json::to_string(s).unwrap(),
            J::Scalar(s) => s.clone(),
        }
    }
}
