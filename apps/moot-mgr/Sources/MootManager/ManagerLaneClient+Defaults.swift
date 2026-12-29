// ManagerLaneClient+Defaults.swift
//
// The production defaults of ManagerLaneClient's init seams: the published lane
// port and system random bytes.

import Foundation
import GeniusLocusKit

extension ManagerLaneClient {
    /// The port in `<configuration directory>/manager-lane.port`, read by
    /// `ManagerLanePortFile.read(at:)`.
    static func publishedPort() -> UInt16? {
        ManagerLanePortFile.read(at: EstateCatalog.configurationDirectory.appendingPathComponent("manager-lane.port"))
    }

    static func systemRandomBytes(_ count: Int) -> [UInt8] {
        var generator = SystemRandomNumberGenerator()
        return (0..<count).map { _ in UInt8.random(in: .min ... .max, using: &generator) }
    }
}
