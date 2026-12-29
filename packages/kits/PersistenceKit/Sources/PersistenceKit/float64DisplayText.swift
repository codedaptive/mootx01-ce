func float64DisplayText(_ value: Double) -> String {
    if value.isNaN { return "NaN" }
    let sign = value.sign == .minus ? "-" : ""
    if value.isInfinite { return sign + "inf" }

    let parts = value.magnitude.description.split(separator: "e")
    let exponent = parts.dropFirst().first.flatMap { Int($0) } ?? 0
    let mantissa = parts[0].split(separator: ".")
    let whole = String(mantissa[0])
    let fraction = mantissa.dropFirst().first.map(String.init) ?? ""
    let digits = fraction == "0" ? whole : whole + fraction
    let pointIndex = whole.count + exponent

    if pointIndex <= 0 {
        return sign + "0." + String(repeating: "0", count: -pointIndex) + digits
    }
    if pointIndex >= digits.count {
        return sign + digits + String(repeating: "0", count: pointIndex - digits.count)
    }
    return "\(sign)\(digits.prefix(pointIndex)).\(digits.dropFirst(pointIndex))"
}
