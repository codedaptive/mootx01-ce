//! `ManifestJsonValue::canonical_json`: the export-manifest codec's canonical
//! writer.

use crate::manifest_json_value::ManifestJsonValue;
use std::fmt::Write;

impl ManifestJsonValue {
    /// This value as canonical JSON, the form Swift's
    /// `ManifestJSONValue.canonicalJSON` writes: compact; object keys sorted by
    /// their UTF-8 bytes; strings escape only `"`, `\` and U+0000–U+001F
    /// (`\b \f \n \r \t`, the rest as lowercase `\u00xx`), leaving `/` and
    /// non-ASCII raw. A number is written as its text.
    pub(crate) fn canonical_json(&self) -> String {
        let mut out = String::new();
        self.write_into(&mut out);
        out
    }

    fn write_into(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Self::Number(text) => out.push_str(text),
            Self::String(text) => write_string(text, out),
            Self::Array(values) => {
                out.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    value.write_into(out);
                }
                out.push(']');
            }
            Self::Object(members) => {
                out.push('{');
                for (index, (key, value)) in members.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    write_string(key, out);
                    out.push(':');
                    value.write_into(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_string(text: &str, out: &mut String) {
    out.push('"');
    for scalar in text.chars() {
        write_scalar(scalar, out);
    }
    out.push('"');
}

fn write_scalar(scalar: char, out: &mut String) {
    match scalar {
        '"' => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        '\u{08}' => out.push_str("\\b"),
        '\u{0C}' => out.push_str("\\f"),
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        // Writing to a String cannot fail.
        c if u32::from(c) < 0x20 => {
            let _ = write!(out, "\\u{:04x}", u32::from(c));
        }
        c => out.push(c),
    }
}
