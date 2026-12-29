/// Marker for the PRODUCTION Keychain authority. The mint
/// license in `InstallationRootAuthority.ensureRoot` — and the activation
/// guard in `DaemonProvider` — refuse to pair a conformer of this marker with
/// anything but a production-layout lock proof and a nil proof context, so a
/// proof-directory lock plus the real data-protection Keychain fails closed
/// BEFORE `SecItemAdd` is reachable. Test fakes must NOT conform unless the
/// test is deliberately proving this refusal.
public protocol ProductionCredentialAuthority {}
