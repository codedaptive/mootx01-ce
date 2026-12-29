extension UpgradeCommand {
    enum SchemaStepOperation: Equatable, Sendable {
        case auditRepair
        case storageLayoutUpgrade
        case locusKitUpgrade
        case schemaOpen
        case formatStamp
        case migrationChain
        case manifestRefresh
    }

    @TaskLocal static var schemaStepRecorder: (@Sendable (SchemaStepOperation) -> Void)?
}
