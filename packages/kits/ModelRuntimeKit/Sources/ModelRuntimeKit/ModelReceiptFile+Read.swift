import Foundation

extension ModelReceiptFile {
    enum ReceiptRead: Error {
        case absent
        case refused(ModelPackageReceiptError)
    }

    private static let bounded = ReceiptRead.refused(
        .tampered("export receipt is not a regular file within the size bound"))
    private static let unreadable = ReceiptRead.refused(.unavailable("export receipt could not be read"))

    static func read(at url: URL) -> Result<Data, ReceiptRead> {
        guard url.isFileURL else { return .failure(.absent) }
        let descriptor = open(url.path, O_RDONLY | O_NOFOLLOW | O_NONBLOCK)
        guard descriptor >= 0 else { return .failure(openFailure(errno, path: url.path)) }
        let handle = FileHandle(fileDescriptor: descriptor, closeOnDealloc: true)
        var status = stat()
        guard fstat(descriptor, &status) == 0 else { return .failure(unreadable) }
        guard (status.st_mode & S_IFMT) == S_IFREG, status.st_size <= off_t(maximumBytes) else {
            return .failure(bounded)
        }
        let data: Data
        do { data = try handle.read(upToCount: maximumBytes + 1) ?? Data() } catch { return .failure(unreadable) }
        return data.count <= maximumBytes ? .success(data) : .failure(bounded)
    }

    private static func openFailure(_ code: Int32, path: String) -> ReceiptRead {
        switch code {
        case ENOENT, ENOTDIR: return .absent
        case ELOOP: return bounded
        default:
            var status = stat()
            guard lstat(path, &status) == 0, (status.st_mode & S_IFMT) != S_IFREG else {
                return .refused(.unavailable("export receipt could not be opened"))
            }
            return bounded
        }
    }
}
