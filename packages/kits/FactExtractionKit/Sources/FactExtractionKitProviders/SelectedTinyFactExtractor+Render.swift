import Foundation
import FactExtractionKit

extension SelectedTinyFactExtractor {
    /// The Tiny prompt for one template over `text` (contract 2.0.0 C5 v2),
    /// byte for byte the model lab's reference implementation in `shared/common/tiny_prompt.py` `render`:
    /// `<|input|>\n### Text:\n{text}\n\n### Template:\n{schema}\n<|output|>`.
    ///
    /// The schema is one key, the template's model list alias (else its
    /// selection key), whose value is a list of one object holding every
    /// non-fixed field under its model alias, set to "". It is pretty-printed
    /// with a 4-space indent and keys sorted by Unicode scalar, as Python's
    /// `json.dumps(indent=4, sort_keys=True, ensure_ascii=False)` writes it.
    /// Fixed fields are never asked for (contract 2.0.0 C1); the parser sets them.
    /// The Rust twin is `SelectedTinyFactExtractor::render`.
    public static func render(library:FactTemplateLibrary,selection:FactTemplateSelection,text:String) throws -> String {
        let layout=try library.layout(selection)
        let fixed=library.templates[selection.template]!.fixed
        // Python sorts str keys by code point; Swift's String `<` is not guaranteed to agree outside ASCII.
        let aliases=layout.fields.filter { fixed[$0] == nil }.map(layout.modelField)
            .sorted { $0.unicodeScalars.lexicographicallyPrecedes($1.unicodeScalars) }
        let object=aliases.isEmpty ? "{}"
            : "{\n" + aliases.map { "            " + quoted($0) + ": \"\"" }.joined(separator:",\n") + "\n        }"
        let schema="{\n    " + quoted(layout.modelList(selection)) + ": [\n        " + object + "\n    ]\n}"
        return "<|input|>\n### Text:\n" + text + "\n\n### Template:\n" + schema + "\n<|output|>"
    }
    /// A JSON string literal as Python's `json.dumps(ensure_ascii=False)` and
    /// serde_json write it: `"` and `\` escaped, the five short control
    /// escapes, every other control character below U+0020 as a lowercase
    /// `\u00xx`, and every other scalar as itself.
    private static func quoted(_ value:String) -> String {
        var out="\""
        for scalar in value.unicodeScalars {
            switch scalar {
            case "\"": out += "\\\""
            case "\\": out += "\\\\"
            case "\n": out += "\\n"
            case "\r": out += "\\r"
            case "\t": out += "\\t"
            case "\u{08}": out += "\\b"
            case "\u{0C}": out += "\\f"
            case _ where scalar.value < 0x20: out += String(format:"\\u%04x",scalar.value)
            default: out.unicodeScalars.append(scalar)
            }
        }
        return out + "\""
    }
}
