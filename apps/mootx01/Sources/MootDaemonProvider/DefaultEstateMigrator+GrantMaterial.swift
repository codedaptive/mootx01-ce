import Foundation

extension DefaultEstateMigrator {

    /// Remove the consumed grant envelope and VERIFY its absence:
    /// "removed after committed success or terminal abort, absence verified".
    ///
    /// A no-op when the transaction consumed no envelope. Genuine absence is
    /// success — the material may already have been removed by a previous
    /// attempt of an idempotent resume. Anything still present after the
    /// unlink is `.grantMaterialRetained`: opaque bookmark bytes outliving
    /// their one use is precisely the containment failure the rule forbids,
    /// so the machine reports it rather than claiming `receiptFinal`.
    func removeGrantMaterial() throws {
        guard let url = transaction.grantMaterialURL else { return }
        if unlink(url.path) != 0, errno != ENOENT {
            throw DaemonProviderError.migrationFault(.grantMaterialRetained)
        }
        var status = stat()
        guard lstat(url.path, &status) != 0, errno == ENOENT else {
            throw DaemonProviderError.migrationFault(.grantMaterialRetained)
        }
    }
}
