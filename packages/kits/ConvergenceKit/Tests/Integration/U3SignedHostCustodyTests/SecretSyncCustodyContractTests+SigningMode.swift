// SecretSyncCustodyContractTests+SigningMode.swift: this signed-host script contract test runs U3SignedHost/run-physical-proof.sh in real bash processes, so it lives in the integration group.
// It holds the managed and manual profile signing-mode test and its bash probes.
import Foundation
import Testing

#if os(macOS)
extension SecretSyncCustodyContractTests {
  @Test("signed host respects managed and manual profile signing modes")
  func signedHostSelectsProfileSigningMode() async throws {
    let packageRoot =
      URL(fileURLWithPath: #filePath)
      .deletingLastPathComponent()
      .deletingLastPathComponent()
      .deletingLastPathComponent()
      .deletingLastPathComponent()
    let script = packageRoot.appendingPathComponent(
      "U3SignedHost/run-physical-proof.sh"
    )
    let temporaryDirectory = FileManager.default.temporaryDirectory
      .appendingPathComponent(UUID().uuidString, isDirectory: true)
    try FileManager.default.createDirectory(
      at: temporaryDirectory,
      withIntermediateDirectories: true
    )
    defer { try? FileManager.default.removeItem(at: temporaryDirectory) }

    let profilePrefix = """
      <?xml version="1.0" encoding="UTF-8"?>
      <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" \
      "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
      <plist version="1.0"><dict>
      """
    let profileSuffix = "</dict></plist>"
    let managedProfile = temporaryDirectory.appendingPathComponent(
      "managed.plist"
    )
    try (profilePrefix + "<key>IsXcodeManaged</key><true/>" + profileSuffix)
      .write(to: managedProfile, atomically: true, encoding: .utf8)
    let manualProfile = temporaryDirectory.appendingPathComponent(
      "manual.plist"
    )
    try (profilePrefix + "<key>IsXcodeManaged</key><false/>" + profileSuffix)
      .write(to: manualProfile, atomically: true, encoding: .utf8)
    let unmarkedProfile = temporaryDirectory.appendingPathComponent(
      "unmarked.plist"
    )
    try (profilePrefix + profileSuffix)
      .write(to: unmarkedProfile, atomically: true, encoding: .utf8)
    let invalidProfile = temporaryDirectory.appendingPathComponent(
      "invalid.plist"
    )
    try (
      profilePrefix
        + "<key>IsXcodeManaged</key><string>unexpected</string>"
        + profileSuffix
    ).write(to: invalidProfile, atomically: true, encoding: .utf8)

    #expect(
      try await signedHostProfileSigningMode(
        script: script,
        profile: managedProfile
      ) == (0, "managed")
    )
    #expect(
      try await signedHostProfileSigningMode(
        script: script,
        profile: manualProfile
      ) == (0, "manual")
    )
    #expect(
      try await signedHostProfileSigningMode(
        script: script,
        profile: unmarkedProfile
      ) == (0, "manual")
    )
    #expect(
      try await signedHostProfileSigningMode(
        script: script,
        profile: invalidProfile
      ).status != 0
    )

    let managedArguments = try await signedHostBuildArguments(
      script: script,
      signingMode: "managed",
      temporaryDirectory: temporaryDirectory
    )
    #expect(managedArguments.contains("CODE_SIGN_STYLE=Automatic"))
    #expect(managedArguments.contains("CODE_SIGN_IDENTITY=Apple Development"))
    #expect(!managedArguments.contains { argument in
      argument.hasPrefix("PROVISIONING_PROFILE_SPECIFIER=")
    })

    let manualArguments = try await signedHostBuildArguments(
      script: script,
      signingMode: "manual",
      temporaryDirectory: temporaryDirectory
    )
    #expect(manualArguments.contains("CODE_SIGN_STYLE=Manual"))
    #expect(
      manualArguments.contains(
        "CODE_SIGN_IDENTITY=Apple Development: Exact Identity"
      )
    )
    #expect(
      manualArguments.contains("PROVISIONING_PROFILE_SPECIFIER=Manual Profile")
    )
  }
}

private func signedHostProfileSigningMode(
  script: URL,
  profile: URL
) async throws -> (status: Int32, mode: String) {
  let process = Process()
  process.executableURL = URL(fileURLWithPath: "/bin/bash")
  process.arguments = [
    "-c",
    """
    source "$1"
    profile_signing_mode_for "$2"
    """,
    "u3-signing-mode",
    script.path,
    profile.path,
  ]
  let result = try await u3RunToExit(
    process,
    label: "signing-mode/\(profile.lastPathComponent)"
  )
  return (
    result.status,
    result.stdout.trimmingCharacters(in: .whitespacesAndNewlines)
  )
}

private func signedHostBuildArguments(
  script: URL,
  signingMode: String,
  temporaryDirectory: URL
) async throws -> [String] {
  let capture = temporaryDirectory.appendingPathComponent(
    "\(signingMode)-arguments.txt"
  )
  let buildLog = temporaryDirectory.appendingPathComponent(
    "\(signingMode)-build.log"
  )
  let process = Process()
  process.executableURL = URL(fileURLWithPath: "/bin/bash")
  process.arguments = [
    "-c",
    """
    source "$1"
    capture_path="$3"
    xcodebuild() { printf '%s\\n' "$@" > "$capture_path"; }
    project_path="/tmp/U3SignedHost.xcodeproj"
    scheme="U3SignedHost"
    signing_identity="Apple Development: Exact Identity"
    team_id="TESTTEAM123"
    application_id="com.example.u3-host"
    profile_name="Manual Profile"
    run_signed_build "$2" "/tmp/U3DerivedData" "$4"
    """,
    "u3-build-arguments",
    script.path,
    signingMode,
    capture.path,
    buildLog.path,
  ]
  guard try await u3RunToExit(
    process,
    label: "build-arguments/\(signingMode)"
  ).status == 0 else {
    return []
  }
  return try String(contentsOf: capture, encoding: .utf8)
    .split(separator: "\n")
    .map(String.init)
}
#endif
