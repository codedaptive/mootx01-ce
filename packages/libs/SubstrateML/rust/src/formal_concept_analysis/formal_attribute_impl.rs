//! Inherent impl of `FormalAttribute`: its constructor.

use super::FormalAttribute;

impl FormalAttribute {
    pub fn new(namespace: &str, key: &str, value: &str) -> Self {
        FormalAttribute {
            namespace: namespace.to_string(),
            key: key.to_string(),
            value: value.to_string(),
        }
    }
}
