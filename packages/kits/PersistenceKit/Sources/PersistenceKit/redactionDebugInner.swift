func redactionDebugInner(_ text: String) -> String {
    var result = ""
    for scalar in text.unicodeScalars {
        switch scalar {
        case "\"": result += "\\\""
        case "\\": result += "\\\\"
        case "\t": result += "\\t"
        case "\r": result += "\\r"
        case "\n": result += "\\n"
        case "\0": result += "\\0"
        case _ where needsDebugUnicodeEscape(scalar):
            result += "\\u{\(String(scalar.value, radix: 16))}"
        default: result.unicodeScalars.append(scalar)
        }
    }
    return result
}

private func needsDebugUnicodeEscape(_ scalar: Unicode.Scalar) -> Bool {
    if scalar.properties.isGraphemeExtend { return true }
    switch scalar.properties.generalCategory {
    case .control, .format, .surrogate, .privateUse, .unassigned, .lineSeparator, .paragraphSeparator:
        return true
    case .spaceSeparator:
        return scalar != " "
    default:
        return false
    }
}
