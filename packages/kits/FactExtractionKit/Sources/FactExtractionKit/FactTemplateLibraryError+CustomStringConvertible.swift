// The text of each `FactTemplateLibraryError` case. It equals Rust's `Display` for
// `FactTemplateLibraryError` (rust/src/fact_template.rs, the `#[error]` strings) byte for
// byte for the same fields, except a `duplicateBit` name with a non-ASCII scalar that the
// two languages' Unicode tables classify differently. The fields need not match across
// ports: `invalidLibrary`'s message is each port's own text (a decoder error, for one).
// The shared vector Tests/Conformance/template_library_error_text_v1.json pins the text in
// both ports. `unsupportedSchemaVersion` ends with `FactTemplateLibrary.schemaVersion`,
// the value Rust writes there as the literal 2.
//
// `duplicateBit` lists its templates as Rust's `{:?}` on a `Vec<String>` does: each name in
// Rust's `str` Debug form (`rustDebug` below). The `duplicateBit` templates the library
// throws are always [a-z0-9_] identifiers (`FactTemplateLibrary.init(definitions:digest:)`
// checks them before the bit checks), so escaping matters only for values a caller builds.
// (`bitHeldByAnotherTemplate`'s `recordedTemplate` comes from the estate's recorded table,
// unchecked, but that case does not escape.) The escaper follows
// Rust's `str` Debug; the two languages' Unicode tables are not claimed to agree for every
// scalar. The vector pins the ASCII escapes, a control, a format scalar and a raw non-ASCII
// letter.

extension FactTemplateLibraryError: CustomStringConvertible {
    public var description: String {
        switch self {
        case .invalidLibrary(let message):
            "invalid template library: \(message)"
        case .mixedSchemaVersions(let versions):
            "template library mixes schema versions [\(versions.map(String.init).joined(separator: ", "))]"
        case .unsupportedSchemaVersion(let template, let version):
            "template library schema_version \(version) (template \(template)) is not supported; "
                + "this product reads schema_version \(FactTemplateLibrary.schemaVersion)"
        case .shapeFields(let template):
            "template \(template)'s fields are not its shape's slots followed by its extras"
        case .shapeRequired(let template):
            "template \(template)'s required fields are not its shape's"
        case .fixedField(let template, let field):
            "template \(template) fixes \(field), which is not a slot or has a blank word"
        case .slotMap(let template, let slot):
            "template \(template)'s slot_map entry \(slot) is not an unfixed slot with a source field"
        case .invalidBit(let template, let bit):
            "template \(template) has bit \(bit), outside 0..=62"
        case .duplicateBit(let bit, let templates):
            "bit \(bit) is carried by [\(templates.map(rustDebug).joined(separator: ", "))]"
        case .reassignedBit(let template, let recordedBit, let libraryBit):
            "template \(template) was recorded with bit \(recordedBit); the library gives it \(libraryBit)"
        case .bitHeldByAnotherTemplate(let bit, let recordedTemplate, let libraryTemplate):
            "bit \(bit) is recorded for \(recordedTemplate); the library gives it to \(libraryTemplate)"
        case .projectionMissing(let template):
            "template \(template) has no projection block"
        case .projectionField(let template, let field):
            "template \(template)'s projection names \(field), which is not one of its fields"
        case .projectionPredicate(let template, let predicate):
            "template \(template)'s projection names predicate \(predicate), which is not in the fact-shape catalog"
        case .projectionGuarantee(let template):
            "template \(template)'s projection can leave a valid fact without a subject or object"
        }
    }
}

/// `text` as Rust's `{:?}` writes a `str`: in double quotes, with `"` and `\` escaped, the
/// named escapes `\n` `\r` `\t` `\0`, and `\u{hex}` for every scalar Rust does not print
/// raw. `'` stays raw inside a `str`.
fileprivate func rustDebug(_ text: String) -> String {
    var out = "\""
    for scalar in text.unicodeScalars {
        switch scalar {
        case "\"": out += "\\\""
        case "\\": out += "\\\\"
        case "\n": out += "\\n"
        case "\r": out += "\\r"
        case "\t": out += "\\t"
        case "\0": out += "\\0"
        default:
            out += rustPrintsRaw(scalar) ? String(scalar) : "\\u{\(String(scalar.value, radix: 16))}"
        }
    }
    return out + "\""
}

/// Whether Rust's `str` Debug writes `scalar` raw: not a control, format, separator (other
/// than the ASCII space), private-use, surrogate or unassigned scalar, and not a grapheme
/// extender.
fileprivate func rustPrintsRaw(_ scalar: Unicode.Scalar) -> Bool {
    if scalar == " " { return true }
    if scalar.properties.isGraphemeExtend { return false }
    switch scalar.properties.generalCategory {
    case .control, .format, .lineSeparator, .paragraphSeparator, .spaceSeparator, .privateUse, .surrogate, .unassigned:
        return false
    default:
        return true
    }
}
