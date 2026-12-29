// DbDeleteCommand+typedConfirmation.swift
//
// The interactive typed confirmation `db delete` asks for on macOS.

import Foundation
import GeniusLocusKit

#if os(macOS)
extension DbDeleteCommand {
    /// The interactive typed confirmation: prints the warning and accepts
    /// only "yes" (case-insensitive, surrounding spaces ignored).
    static func typedConfirmation(_ record: EstateRecord) -> Bool {
        print("Delete estate '\(record.name)' at \(record.directory.path) and all its data? This is irreversible.")
        print("Type 'yes' to confirm: ", terminator: "")
        return readLine()?.trimmingCharacters(in: .whitespaces).lowercased() == "yes"
    }
}
#endif
