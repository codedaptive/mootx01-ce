// DrawerStore+subjectRefusedMarker.swift
//
// `subjectRefusedMarker`: The `subject_pipeline_version` value a producer's refusal leaves on a
// drawer whose subject stays NULL: `<pipeline>:refused`.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// The `subject_pipeline_version` value a producer's refusal leaves on a
    /// drawer whose subject stays NULL: `<pipeline>:refused`. The producer's
    /// own debt predicate excludes it; every other producer still sees the
    /// row as debt.
    public static func subjectRefusedMarker(for pipelineVersion: String) -> String {
        "\(pipelineVersion):refused"
    }
}
