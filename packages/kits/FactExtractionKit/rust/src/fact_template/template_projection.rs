use super::{FactTemplateLibrary, FactTemplatePayload};
use crate::normalize_text;

/// The stored searchable triple of `payload` under `library`: its template's
/// projection block (`FactTemplateProjectionRule::project`), then subject and
/// object through `normalize_text`. Empty strings when the template is not in
/// `library` or nothing qualifies. The library is a parameter because the
/// payload records only its library's digest; the re-projection passes the
/// installed library. Swift: `FactTemplateProjection.project(_:library:)`.
pub fn template_projection(payload: &FactTemplatePayload, library: &FactTemplateLibrary) -> (String, String, String) {
    let Some(rule) = library.templates.get(&payload.template).and_then(|d| d.projection.as_ref()) else {
        return (String::new(), String::new(), String::new());
    };
    let (subject, predicate, object) = rule.project(&payload.fields);
    (normalize_text(&subject), predicate, normalize_text(&object))
}
