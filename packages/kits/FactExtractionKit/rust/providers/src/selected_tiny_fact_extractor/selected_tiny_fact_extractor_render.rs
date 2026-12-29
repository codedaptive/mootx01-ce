use fact_extraction_kit::*;
use std::collections::BTreeMap;

use super::SelectedTinyFactExtractor;

impl SelectedTinyFactExtractor {
    /// The Tiny prompt for one template over `text` (contract 2.0.0 C5 v2),
    /// byte for byte as the reference generator, `shared/common/tiny_prompt.py` `render`:
    /// `<|input|>\n### Text:\n{text}\n\n### Template:\n{schema}\n<|output|>`.
    ///
    /// The schema is one key, the template's model list alias (else its
    /// selection key), whose value is a list of one object holding every
    /// non-fixed field under its model alias, set to "", pretty-printed with a
    /// 4-space indent over `BTreeMap`s (keys in code-point order), as Python's
    /// `json.dumps(indent=4, sort_keys=True, ensure_ascii=False)` writes it.
    /// Fixed fields are never asked for (contract 2.0.0 C1); the parser sets
    /// them. Swift: `SelectedTinyFactExtractor.render`.
    pub fn render(
        library: &FactTemplateLibrary,
        selection: &FactTemplateSelection,
        text: &str,
    ) -> Result<String, FactExtractionError> {
        let layout = library.layout(selection)?;
        let fixed = &library.templates[&selection.template].fixed;
        let fields = layout
            .fields
            .iter()
            .filter(|f| !fixed.contains_key(*f))
            .map(|f| (layout.model_field(f).to_owned(), String::new()))
            .collect::<BTreeMap<_, _>>();
        let schema = BTreeMap::from([(layout.model_key(selection), vec![fields])]);
        let mut bytes = Vec::new();
        let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
        let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, formatter);
        serde::Serialize::serialize(&schema, &mut serializer)
            .map_err(|e| FactExtractionError::InvalidRequest(e.to_string()))?;
        let json = String::from_utf8(bytes)
            .map_err(|e| FactExtractionError::InvalidRequest(e.to_string()))?;
        Ok(format!("<|input|>\n### Text:\n{text}\n\n### Template:\n{json}\n<|output|>"))
    }
}
