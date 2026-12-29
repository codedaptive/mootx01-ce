// print.swift
//
// Shadows `Swift.print` inside the mootx01 module so every unqualified `print`
// goes through `Mootx01Output`. Unbound, it is `Swift.print` with the same
// bytes and the same stdio buffering.

func print(_ items: Any..., separator: String = " ", terminator: String = "\n") {
    let text = items.map { String(describing: $0) }.joined(separator: separator)
    Mootx01Output.standardOutput(text + terminator) {
        Swift.print(text, terminator: terminator)
        return true
    }
}
