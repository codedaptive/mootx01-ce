import Foundation

extension CanonicalFactNormalizer {
    struct DateValue {
        let value: String
        let precision: CanonicalTemporalPrecision
    }

    static func normalizeDate(_ input: String) -> DateValue? {
        let value = input.lowercased()
        if value.contains(":") { return normalizeDateTime(value) }
        if value.hasSuffix("日") {
            let pieces = String(value.dropLast()).components(separatedBy: "年")
            guard pieces.count <= 2 else { return nil }
            let year = pieces.count == 2 ? Int(pieces[0]) : nil
            if pieces.count == 2 && year == nil { return nil }
            let monthDay = pieces.last!.components(separatedBy: "月")
            guard monthDay.count == 2, let month = Int(monthDay[0]), let day = Int(monthDay[1]) else { return nil }
            if let year {
                guard validDate(year: year, month: month, day: day) else { return nil }
                return DateValue(value: String(format: "%04d-%02d-%02d", year, month, day), precision: .day)
            }
            guard validMonthDay(month: month, day: day) else { return nil }
            return DateValue(value: String(format: "--%02d-%02d", month, day), precision: .monthDay)
        }
        if let parts = captures(#"^(\d{4})-(\d{2})-(\d{2})$"#, value),
           let year = Int(parts[0]), let month = Int(parts[1]), let day = Int(parts[2]),
           validDate(year: year, month: month, day: day) {
            return DateValue(value: String(format: "%04d-%02d-%02d", year, month, day), precision: .day)
        }
        if let parts = captures(#"^--(\d{2})-(\d{2})$"#, value),
           let month = Int(parts[0]), let day = Int(parts[1]), validMonthDay(month: month, day: day) {
            return DateValue(value: String(format: "--%02d-%02d", month, day), precision: .monthDay)
        }
        if let parts = captures(#"^(\d{4})-(\d{2})$"#, value),
           let year = Int(parts[0]), let month = Int(parts[1]), (1...9999).contains(year), (1...12).contains(month) {
            return DateValue(value: String(format: "%04d-%02d", year, month), precision: .month)
        }
        if let parts = captures(#"^(\d{4})$"#, value), let year = Int(parts[0]), (1...9999).contains(year) {
            return DateValue(value: String(format: "%04d", year), precision: .year)
        }

        let tokens = value.replacingOccurrences(of: ",", with: " ")
            .split(whereSeparator: { $0.isWhitespace })
            .map { String($0).trimmingCharacters(in: .punctuationCharacters) }
            .filter { !$0.isEmpty && !["de", "del"].contains($0) }
        guard !tokens.isEmpty else { return nil }
        let monthNames: [String: Int] = [
            "january": 1, "jan": 1, "february": 2, "feb": 2, "march": 3, "mar": 3,
            "april": 4, "apr": 4, "may": 5, "june": 6, "jun": 6,
            "july": 7, "jul": 7, "august": 8, "aug": 8, "september": 9, "sep": 9,
            "sept": 9, "october": 10, "oct": 10, "november": 11, "nov": 11,
            "december": 12, "dec": 12,
            "enero": 1, "janvier": 1, "januar": 1, "gennaio": 1, "janeiro": 1,
            "febrero": 2, "février": 2, "fevrier": 2, "februar": 2, "febbraio": 2, "fevereiro": 2,
            "marzo": 3, "mars": 3, "märz": 3, "maerz": 3, "março": 3, "marco": 3,
            "abril": 4, "avril": 4, "aprile": 4,
            "mayo": 5, "mai": 5, "maggio": 5, "maio": 5,
            "junio": 6, "juin": 6, "juni": 6, "giugno": 6, "junho": 6,
            "julio": 7, "juillet": 7, "juli": 7, "luglio": 7, "julho": 7,
            "agosto": 8, "août": 8, "aout": 8,
            "septiembre": 9, "setiembre": 9, "septembre": 9, "settembre": 9, "setembro": 9,
            "octubre": 10, "octobre": 10, "oktober": 10, "ottobre": 10, "outubro": 10,
            "noviembre": 11, "novembre": 11, "novembro": 11,
            "diciembre": 12, "décembre": 12, "decembre": 12, "dezember": 12, "dicembre": 12, "dezembro": 12,
        ]
        func ordinal(_ token: String) -> Int? {
            let clean = token.replacingOccurrences(of: #"(st|nd|rd|th|er)$"#, with: "", options: .regularExpression)
            guard clean.count <= 2 else { return nil }
            return Int(clean)
        }

        // Month DD [YYYY], including the common ordinal suffix.
        if let month = monthNames[tokens[0]], tokens.count >= 2,
           let day = ordinal(tokens[1]), validMonthDay(month: month, day: day) {
            if tokens.count == 2 {
                return DateValue(value: String(format: "--%02d-%02d", month, day), precision: .monthDay)
            }
            if tokens.count == 3, let year = Int(tokens[2]), (1...9999).contains(year),
               validDate(year: year, month: month, day: day) {
                return DateValue(value: String(format: "%04d-%02d-%02d", year, month, day), precision: .day)
            }
            return nil
        }
        // DD Month [YYYY].
        if let day = ordinal(tokens[0]), tokens.count >= 2, let month = monthNames[tokens[1]],
           validMonthDay(month: month, day: day) {
            if tokens.count == 2 {
                return DateValue(value: String(format: "--%02d-%02d", month, day), precision: .monthDay)
            }
            if tokens.count == 3, let year = Int(tokens[2]), (1...9999).contains(year),
               validDate(year: year, month: month, day: day) {
                return DateValue(value: String(format: "%04d-%02d-%02d", year, month, day), precision: .day)
            }
            return nil
        }
        // Month YYYY retains month precision; it does not become an invented day.
        if tokens.count == 2, tokens[1].count == 4, let month = monthNames[tokens[0]],
           let year = Int(tokens[1]), (1...9999).contains(year) {
            return DateValue(value: String(format: "%04d-%02d", year, month), precision: .month)
        }
        return nil
    }
}
