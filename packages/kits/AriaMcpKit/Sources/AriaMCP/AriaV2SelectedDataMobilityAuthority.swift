/// Routes the selected v2 mobility operations to the authority that owns
/// their typed lower seam. Vault lifecycle custody remains with its job
/// registry; the direct GLK/VaultKit authority owns the lowers listed in
/// `AriaV2DataMobilityLower.supported`.
struct AriaV2SelectedDataMobilityAuthority: AriaV2DataMobilityAuthority {
    let lifecycle: AriaV2VaultLifecycleAuthority
    let direct: AriaV2GeniusLocusDataMobilityAuthority

    func execute(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome {
        if AriaV2DataMobilityLower.supported.contains(request.tool) {
            return try await direct.execute(request)
        }
        return try await lifecycle.execute(request)
    }
}
