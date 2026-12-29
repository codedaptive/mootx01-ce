/// The same estate opened again, as a process restart does.
public func reopen(_ device: Device) async throws -> Device {
    try await openDevice(at: device.url)
}
