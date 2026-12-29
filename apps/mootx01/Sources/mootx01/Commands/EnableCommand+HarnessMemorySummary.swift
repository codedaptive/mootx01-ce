extension EnableCommand {
    static func harnessMemorySummary(hookPath: String) -> String {
        """

        Harness Memory Mode will make these changes:

          1. ~/.claude/settings.json  — set "autoMemoryEnabled": false
                                      — add a PreToolUse hook entry
             (backup written before edit)
          2. \(hookPath)
             installed, made executable
          3. ~/.claude/CLAUDE.md  — append memory-governance block
             (created if absent)

        Project memory writes will be intercepted and filed in the MOOTx01 estate.
        Disable with `mootx01 disable harness-memory` to reverse all changes.


        """
    }
}
