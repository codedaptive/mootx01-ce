// JSONTypedValue.swift
//
// The JSON-encodable TypedValue facade for .array values.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

// JSON-encodable TypedValue facade for .array values.
struct JSONTypedValue: Codable {
    let type: String
    let value: String

    init(_ tv: TypedValue) {
        self.type = tv.typeDescription
        switch tv {
        case .null: self.value = ""
        case .bool(let b): self.value = b ? "true" : "false"
        case .int(let i): self.value = String(i)
        case .bitmap(let i): self.value = String(i)
        case .float(let d): self.value = String(d)
        case .text(let s): self.value = s
        case .blob(let d): self.value = d.base64EncodedString()
        case .uuid(let u): self.value = u.uuidString
        case .timestamp(let d): self.value = ISO8601.string(from: d)
        case .json(let d): self.value = String(data: d, encoding: .utf8) ?? ""
        case .hlc(let h): self.value = String(h.packed)
        case .fingerprint(let fp): self.value = "\(fp.block0):\(fp.block1):\(fp.block2):\(fp.block3)"
        case .array: self.value = "[nested]"
        }
    }
}
