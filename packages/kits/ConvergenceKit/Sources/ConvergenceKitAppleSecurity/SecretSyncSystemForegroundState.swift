#if os(iOS)
  @preconcurrency import UIKit
#elseif os(macOS)
  @preconcurrency import AppKit
#endif

struct SecretSyncSystemForegroundState: SecretSyncForegroundStateProviding {
  func isForegroundActive() async -> Bool {
    await MainActor.run {
      #if os(iOS)
        UIApplication.shared.applicationState == .active
      #elseif os(macOS)
        NSApplication.shared.isActive
      #else
        false
      #endif
    }
  }
}
