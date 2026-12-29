import Foundation

extension PayloadFile {
    static func place(into directory: URL, from sourceDirectories: [URL]) -> PayloadFileOutcome<Self> {
        let target = directory.appendingPathComponent(fileName)
        let own = directory.standardizedFileURL.path
        let source = sourceDirectories
            .filter { $0.standardizedFileURL.path != own }
            .map { $0.appendingPathComponent(fileName) }
            .first(where: isRegularFile)
        guard let source else { return isRegularFile(target) ? .unchanged : .missing }
        if isRegularFile(target), let installed = try? Data(contentsOf: target),
           let wanted = try? Data(contentsOf: source), installed == wanted {
            return .unchanged
        }
        return replace(target, from: source, in: directory)
    }

    private static func replace(_ target: URL, from source: URL, in directory: URL) -> PayloadFileOutcome<Self> {
        let fm = FileManager.default
        let staging = directory.appendingPathComponent(
            ".staging-\(stagingTag)-\(getpid())-\(DispatchTime.now().uptimeNanoseconds)")
        do {
            try fm.createDirectory(at: directory, withIntermediateDirectories: true)
            try fm.copyItem(at: source, to: staging)
        } catch {
            try? fm.removeItem(at: staging)
            return .failed(reason: "\(source.path) could not be copied: \(posixText(error))")
        }
        guard rename(staging.path, target.path) == 0 else {
            let reason = String(cString: strerror(errno))
            try? fm.removeItem(at: staging)
            return .failed(reason: "\(target.path) could not be replaced: \(reason)")
        }
        return .placed
    }
}

private func posixText(_ error: Error) -> String {
    let nsError = error as NSError
    let posix = nsError.domain == NSPOSIXErrorDomain ? nsError : nsError.userInfo[NSUnderlyingErrorKey] as? NSError
    guard let posix, posix.domain == NSPOSIXErrorDomain, let code = Int32(exactly: posix.code) else {
        return error.localizedDescription
    }
    return String(cString: strerror(code))
}

private func isRegularFile(_ url: URL) -> Bool {
    var status = stat()
    return lstat(url.path, &status) == 0 && status.st_mode & S_IFMT == S_IFREG
}
