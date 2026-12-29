import Foundation

extension FilesystemBackend {
    func claimedFileName(for jobID: JobID) throws -> String? {
        try Self.frontierEntries(curDir, probe: "claimedFileName")
            .sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
            .first { name in
                guard name.hasSuffix("-\(jobID.rawValue)"),
                      let data = try? Data(contentsOf: curDir.appendingPathComponent(name)),
                      let job = try? WireFormat.decoder.decode(Job.self, from: data)
                else { return false }
                return job.id == jobID
            }
    }
}
