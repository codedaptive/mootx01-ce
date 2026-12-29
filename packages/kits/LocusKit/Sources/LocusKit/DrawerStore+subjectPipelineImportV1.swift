// DrawerStore+subjectPipelineImportV1.swift
//
// `subjectPipelineImportV1`: Pipeline-version tag for subjects provided by a batch seed file via
// the `moot_json_import` lane (schema v1.1).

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
    /// Pipeline-version tag for subjects provided by a batch seed file
    /// via the `moot_json_import` lane (schema v1.1). Sits at the bottom
    /// of the trust ladder — regenerable by every higher-tier producer.
    /// Records imported WITHOUT a subject carry NULL and are ordinary
    /// subject-debt candidates for the AI backfill lane.
    public static let subjectPipelineImportV1 = "import-v1"
}
