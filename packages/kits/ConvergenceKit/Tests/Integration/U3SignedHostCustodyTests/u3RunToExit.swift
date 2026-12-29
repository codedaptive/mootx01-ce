// u3RunToExit.swift: runs one process to exit and captures both streams; the signed-host contract tests share it.
import Darwin
import Foundation
import Testing

#if os(macOS)
/// Launches the configured process and captures both streams without holding a
/// cooperative-pool thread while awaiting exit. After exit and both EOFs, the
/// stderr phase line reports spawn, EOF and termination-handler timings.
func u3RunToExit(
  _ process: Process,
  label: String
) async throws -> (status: Int32, stdout: String, stderr: String) {
  let stdout = Pipe()
  let stderr = Pipe()
  process.standardInput = FileHandle.nullDevice
  process.standardOutput = stdout
  process.standardError = stderr
  let output = u3Drain(stdout)
  let errors = u3Drain(stderr)
  defer {
    stdout.fileHandleForReading.readabilityHandler = nil
    stderr.fileHandleForReading.readabilityHandler = nil
  }

  let start = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
  var spawnReturn = start
  let exit = try await withCheckedThrowingContinuation {
    (exited: CheckedContinuation<(status: Int32, reap: UInt64), Error>) in
    process.terminationHandler = {
      let reap = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
      exited.resume(returning: ($0.terminationStatus, reap))
    }
    do {
      try process.run()
      spawnReturn = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    } catch {
      process.terminationHandler = nil
      exited.resume(throwing: error)
    }
  }
  let capturedOutput = await output.reduce(into: (data: Data(), eof: UInt64(0))) {
    $0.data.append($1.data)
    $0.eof = $1.eof
  }
  let capturedErrors = await errors.reduce(into: (data: Data(), eof: UInt64(0))) {
    $0.data.append($1.data)
    $0.eof = $1.eof
  }
  FileHandle.standardError.write(Data(
    """
    u3 launch \(label) pid=\(process.processIdentifier) spawn_return_ms=\((spawnReturn - start) / 1_000_000) stdout_eof_ms=\((capturedOutput.eof - start) / 1_000_000) stderr_eof_ms=\((capturedErrors.eof - start) / 1_000_000) reap_ms=\((exit.reap - start) / 1_000_000) reap_uptime_ms=\(exit.reap / 1_000_000) exit=\(exit.status): \(Test.current?.name ?? "outside a test")\n
    """.utf8
  ))
  return (
    exit.status,
    String(decoding: capturedOutput.data, as: UTF8.self),
    String(decoding: capturedErrors.data, as: UTF8.self)
  )
}

/// Drains each chunk as it arrives, with the EOF time captured in the handler
/// rather than when the suspended caller gets its next turn on the pool.
private func u3Drain(_ pipe: Pipe) -> AsyncStream<(data: Data, eof: UInt64)> {
  AsyncStream { chunks in
    pipe.fileHandleForReading.readabilityHandler = { handle in
      let chunk = handle.availableData
      if chunk.isEmpty {
        let eof = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
        handle.readabilityHandler = nil
        chunks.yield((chunk, eof))
        chunks.finish()
      } else {
        chunks.yield((chunk, 0))
      }
    }
  }
}
#endif
