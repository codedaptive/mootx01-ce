// Swift declaration tables derived from packed JSON tables.

import Foundation

extension CompleteJSON {
    private static func fields(_ value: Value) -> (String, String)? {
        guard let signature = value.string,
              let match = signature.range(of: #"^(?:(?:public|private|fileprivate|internal|open|static|class|final|mutating|nonmutating|override|required|convenience|indirect|lazy)[\s\x{001c}-\x{001f}]+)*(func|let|var|enum|init|struct|extension|typealias|actor|protocol|class)(?![\p{L}\p{N}_])"#, options: .regularExpression) else { return nil }
        let kind = String(String.UnicodeScalarView(signature[match].unicodeScalars.split(whereSeparator: isPythonWhitespace).last ?? []))
        if kind == "init" { return (kind, "") }
        let tail = String(signature[match.upperBound...])
        if let name = tail.range(of: #"^[\s\x{001c}-\x{001f}]+([A-Za-z_][A-Za-z_0-9]*)"#, options: .regularExpression) { return (kind, strip(String(tail[name]))) }
        return kind == "func" ? (kind, "") : nil
    }
    private static func unpack(_ value: Value) throws -> Value {
        if let vs = value.items { return .array(try vs.map(unpack)) }
        guard let fs = value.fields else { return value }
        if let table = value["$packedTable"] {
            guard fs.count == 1, table.fields?.count == 2, let columns = table["columns"]?.items,
                  !columns.isEmpty, columns.allSatisfy({ $0.string != nil }), Set(columns.map { Array($0.string!.unicodeScalars) }).count == columns.count,
                  let rows = table["rows"]?.items else { throw Invalid.json }
            return .array(try rows.map { row in
                guard let items = row.items, items.count == columns.count else { throw Invalid.json }
                return .object(try zip(columns, items).map { Field(key: $0.0.string!, value: try unpack($0.1)) })
            })
        }
        return .object(try fs.map { Field(key: $0.key, value: try unpack($0.value)) })
    }
    private static func derive(_ value: Value) throws -> Value {
        if let vs = value.items { return .array(try vs.map(derive)) }
        guard let fs = value.fields else { return value }
        guard value["$swiftDeclarations"] == nil else { throw Invalid.json }
        if fs.count == 1, let table = value["$packedTable"], let columns = table["columns"]?.items,
           let rows = table["rows"]?.items, !rows.isEmpty,
           let k = columns.firstIndex(of: .string("kind")), let n = columns.firstIndex(of: .string("name")), let s = columns.firstIndex(of: .string("signature")),
           rows.allSatisfy({ row in
               guard let items = row.items, items.count == columns.count, let f = fields(items[s]) else { return false }
               return items[k] == .string(f.0) && items[n] == .string(f.1)
           }) {
            let kept = columns.indices.filter { $0 != k && $0 != n }
            return object([("$swiftDeclarations", object([("columns", .array(kept.map { columns[$0] })), ("originalColumns", .array(columns)),
                ("rows", .array(try rows.map { row in .array(try kept.map { try derive(row.items![$0]) }) }))]))])
        }
        return .object(try fs.map { Field(key: $0.key, value: try derive($0.value)) })
    }
    static func declarations(_ source: String, count: (String) -> Int) -> String {
        let ls = lines(source); var out = ""; var state: String?; var i = 0
        while i < ls.count {
            if fence(ls[i], pattern: #"^ {0,3}(`{3,}|~{3,})"#, state: &state) { out += ls[i]; i += 1; continue }
            if state == nil && ls[i] == legend && i + 1 < ls.count, let original = try? parse(strip(ls[i+1])),
               (try? unpack(original)) != nil, let encoded = try? derive(original), encoded != original {
                out += ls[i] + declarationLegend + dump(encoded) + ending(ls[i+1]); i += 2
            } else { out += ls[i]; i += 1 }
        }
        return count(out) < count(source) ? out : source
    }
}
