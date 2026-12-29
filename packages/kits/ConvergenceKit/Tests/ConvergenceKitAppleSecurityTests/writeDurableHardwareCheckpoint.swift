import ConvergenceKit
import Darwin
import Foundation

@testable import ConvergenceKitAppleSecurity

private struct HardwareCheckpoint: Codable {
  let deviceID: UUID
  let credentialID: UUID
  let signingHandleID: UUID
  let agreementHandleID: UUID
}

func writeDurableHardwareCheckpoint(
  _ generation: SecretSyncCustodyCredentialGeneration,
  directory: URL
) throws {
  try FileManager.default.createDirectory(
    at: directory,
    withIntermediateDirectories: false,
    attributes: [.posixPermissions: NSNumber(value: 0o700)]
  )
  let checkpoint = HardwareCheckpoint(
    deviceID: generation.deviceID.rawValue,
    credentialID: generation.credentialID.rawValue,
    signingHandleID: generation.signingHandle.rawValue,
    agreementHandleID: generation.agreementHandle.rawValue
  )
  let bytes = try JSONEncoder().encode(checkpoint)
  let file = directory.appendingPathComponent("checkpoint.json")
  let descriptor = open(
    file.path, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW,
    S_IRUSR | S_IWUSR
  )
  guard descriptor >= 0 else { throw SecretSyncCustodyError.cryptographicFailure }
  defer { close(descriptor) }
  try bytes.withUnsafeBytes { rawBuffer in
    guard var pointer = rawBuffer.baseAddress else { return }
    var remaining = rawBuffer.count
    while remaining > 0 {
      let count = write(descriptor, pointer, remaining)
      guard count > 0 else { throw SecretSyncCustodyError.cryptographicFailure }
      remaining -= count
      pointer = pointer.advanced(by: count)
    }
  }
  guard fsync(descriptor) == 0 else {
    throw SecretSyncCustodyError.cryptographicFailure
  }
  let directoryDescriptor = open(
    directory.path, O_RDONLY | O_DIRECTORY | O_NOFOLLOW
  )
  guard directoryDescriptor >= 0 else {
    throw SecretSyncCustodyError.cryptographicFailure
  }
  defer { close(directoryDescriptor) }
  guard fsync(directoryDescriptor) == 0 else {
    throw SecretSyncCustodyError.cryptographicFailure
  }
}
