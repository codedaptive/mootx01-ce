// CappedDownload.swift
//
// One bounded https download to a file.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

/// One https download to a file, bounded: a redirect to a URL that is not
/// https is refused before it is followed, the transfer is cancelled once the
/// bytes written pass `cap` (the server's stated length is only an early
/// refusal), and a transfer silent for `fetchIdleTimeoutSeconds` gives up.
final class CappedDownload: NSObject, URLSessionDownloadDelegate, @unchecked Sendable {
    private let destination: URL
    private let cap: Int64
    private let lock = NSLock()
    private var continuation: CheckedContinuation<Void, Error>?
    private var failure: ModelInstallError?
    private var moved = false

    init(destination: URL, cap: Int64) { self.destination = destination; self.cap = cap }

    /// Why the download stopped, once it has (for the delegate tests).
    var failureReason: String? { lock.withLock { failure?.reason } }

    /// URLSession's idle bound for a model fetch: a transfer that moves no
    /// byte for 60 s gives up.
    static let fetchIdleTimeoutSeconds: TimeInterval = 60

    /// Download `url` to `destination`, at most `cap` bytes. `protocolClasses`
    /// go ahead of the system's (empty but in tests, which serve the transfer
    /// from a stand-in `URLProtocol`).
    ///
    /// - Throws: `ModelInstallError` naming why the download stopped.
    static func fetch(_ url: URL, to destination: URL, cap: Int64, protocolClasses: [AnyClass] = []) async throws {
        guard url.scheme == "https" else { throw ModelInstallError("\(url.absoluteString) is not an https URL") }
        let download = CappedDownload(destination: destination, cap: cap)
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = fetchIdleTimeoutSeconds
        if !protocolClasses.isEmpty { configuration.protocolClasses = protocolClasses + (configuration.protocolClasses ?? []) }
        let session = URLSession(configuration: configuration, delegate: download, delegateQueue: nil)
        defer { session.finishTasksAndInvalidate() }
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
            download.lock.withLock { download.continuation = continuation }
            session.downloadTask(with: url).resume()
        }
    }

    private func fail(_ reason: String, httpStatus: Int? = nil, task: URLSessionTask) {
        lock.withLock { if failure == nil { failure = ModelInstallError(reason, httpStatus: httpStatus) } }
        task.cancel()
    }

    func urlSession(_ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse,
                    newRequest request: URLRequest, completionHandler: @escaping (URLRequest?) -> Void) {
        guard request.url?.scheme == "https" else {
            fail("a redirect to \(request.url?.absoluteString ?? "an unknown URL") is not https", task: task)
            completionHandler(nil)
            return
        }
        completionHandler(request)
    }

    func urlSession(_ session: URLSession, downloadTask: URLSessionDownloadTask, didWriteData bytesWritten: Int64,
                    totalBytesWritten: Int64, totalBytesExpectedToWrite: Int64) {
        if totalBytesWritten > cap || totalBytesExpectedToWrite > cap {
            fail("the transfer passed its cap of \(cap) bytes", task: downloadTask)
        }
    }

    func urlSession(_ session: URLSession, downloadTask: URLSessionDownloadTask, didFinishDownloadingTo location: URL) {
        let status = (downloadTask.response as? HTTPURLResponse)?.statusCode
        guard status == 200, downloadTask.response?.url?.scheme == "https" else {
            fail("the server answered \(status.map(String.init) ?? "nothing")", httpStatus: status, task: downloadTask)
            return
        }
        let size = ((try? FileManager.default.attributesOfItem(atPath: location.path))?[.size] as? NSNumber)?.int64Value ?? .max
        guard size <= cap else { fail("the transfer passed its cap of \(cap) bytes", task: downloadTask); return }
        do {
            try FileManager.default.moveItem(at: location, to: destination)
            lock.withLock { moved = true }
        } catch { fail("the download could not be kept: \(error.localizedDescription)", task: downloadTask) }
    }

    func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        let (continuation, failure, moved) = lock.withLock { () -> (CheckedContinuation<Void, Error>?, ModelInstallError?, Bool) in
            defer { self.continuation = nil }
            return (self.continuation, self.failure, self.moved)
        }
        if let failure { continuation?.resume(throwing: failure) }
        else if let error { continuation?.resume(throwing: ModelInstallError(error.localizedDescription)) }
        else if moved { continuation?.resume() }
        else { continuation?.resume(throwing: ModelInstallError("the download ended without a file")) }
    }
}
