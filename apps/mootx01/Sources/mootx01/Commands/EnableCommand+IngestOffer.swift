import Foundation
import MootInstallerCore

extension EnableCommand {
    static func runIngestOffer(
        homeDirectory: URL,
        daemon: some DaemonClient,
        ingestAll: Bool,
        input: () -> String?,
        output: (String) -> Void
    ) async {
        let projectMemories = HarnessMemoryIngest.scanProjects(homeDirectory: homeDirectory)
            .sorted(by: { $0.key < $1.key })
        guard !projectMemories.isEmpty else {
            output("No existing project memories found — nothing to ingest.\n")
            return
        }

        output("Found memories to ingest:\n")
        for (slug, files) in projectMemories {
            output("  \(slug): \(files.count) file(s)\n")
        }
        output("\n")
        output("Note: existing project memories will be MOVED into the estate (source files\n")
        output("removed after confirmed writes). Estate machinery grades claims over time;\n")
        output("old secrets should be withdrawn or re-filed restricted after ingest.\n")
        output("\n")

        var allResults: [IngestResult] = []
        var declinedFiles = 0
        var ingestRemaining = ingestAll

        for (slug, files) in projectMemories {
            let (step, next) = SweepStep.decide(carriedAll: ingestRemaining) {
                output("  Ingest \(files.count) file(s) from '\(slug)'? [y/N/all] ")
                return PromptAnswer(sweep: input() ?? "")
            }
            ingestRemaining = next
            if step == .skip {
                output("  Skipped '\(slug)'\n")
                declinedFiles += files.count
                continue
            }

            var slugResults: [IngestResult] = []
            for fileURL in files {
                let result = await HarnessMemoryIngest.ingestFile(
                    fileURL, projectSlug: slug, daemon: daemon
                )
                switch result.outcome {
                case .filed, .matched, .discardedIndex:
                    break
                case .skipped(let reason):
                    output("  skip \(result.fileName): \(reason)\n")
                case .failed(let reason):
                    output("  fail \(result.fileName): \(reason)\n")
                }
                slugResults.append(result)
            }
            output("  \(slug): \(HarnessMemoryIngest.summaryLine(slugResults))\n")
            allResults.append(contentsOf: slugResults)
            HarnessMemoryIngest.removeEmptyMemoryDir(projectSlug: slug, homeDirectory: homeDirectory)
        }

        output("\n")
        output("Ingest complete: \(HarnessMemoryIngest.summaryLine(allResults)); declined \(declinedFiles)\n")
    }
}
