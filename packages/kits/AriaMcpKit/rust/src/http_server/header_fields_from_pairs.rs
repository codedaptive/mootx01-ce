//! `HeaderFields::from_pairs`: picks the Host, Origin and Accept values out of
//! a parsed head.

use super::header_fields::HeaderFields;
use serving_lib::trim_ows;

impl HeaderFields {
    /// The fields from the `(name, raw value)` pairs of `head_lines::head_lines`:
    /// names compared in any ASCII case, the last occurrence of a name wins, and
    /// each value is trimmed of SP and HTAB only.
    pub(super) fn from_pairs(headers: &[(&str, &str)]) -> HeaderFields {
        let mut fields = HeaderFields::default();
        for (name, value) in headers {
            let slot = if name.eq_ignore_ascii_case("host") {
                &mut fields.host
            } else if name.eq_ignore_ascii_case("origin") {
                &mut fields.origin
            } else if name.eq_ignore_ascii_case("accept") {
                &mut fields.accept
            } else {
                continue;
            };
            *slot = Some(trim_ows(value).to_owned());
        }
        fields
    }
}
