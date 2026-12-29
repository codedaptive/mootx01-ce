extension VaultJobRegistry {

    /// Transition a job to `failed` with the fixed data-mobility refusal text,
    /// and write `cause` to stderr only, so no path or estate content reaches
    /// `moot_vault_job`.
    ///
    /// - Parameters:
    ///   - jobID: the UUID string that `checkAndRegister` returned.
    ///   - tool: the tool that launched the job, named in the stderr line.
    ///   - cause: the error that ended the job.
    func fail(jobID: String, tool: String, cause: any Error) {
        Logging.stderr.log("[aria-mcp] \(tool) refused: \(String(describing: cause))")
        fail(
            jobID: jobID,
            errorMsg: "The requested data-mobility operation is unavailable in the selected estate.")
    }
}
