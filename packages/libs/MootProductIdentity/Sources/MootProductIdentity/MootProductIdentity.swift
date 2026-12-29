// MootProductIdentity.swift
//
// The product's identity, spelled once. Everything that names the product on
// disk, in logs, to launchd, to the Keychain or to the operating system reads
// these; nothing else repeats the strings. The two roots are spelled by hand
// here; every other product and vendor value is a root plus a suffix, composed
// in the `MootProductIdentity+*.swift` extensions. Plain folder, file and scheme
// names are literals beside them.
//
// Two roots, two meanings:
//
// - `productRoot` (`com.mootx01`): what the product names for itself and
//   controls outright: its configuration folder, its log subsystem, its
//   launchd labels, the Keychain items it mints for its own state, its
//   preference keys and its thread and queue labels. No code creates an
//   Enterprise folder; `applicationSupportFolder` is `com.mootx01.ce` in every
//   build (see `Storage`).
// - `vendorRoot` (`com.codedaptive.mootx01`): what Apple ties to the signing
//   identity and the developer account: bundle identifiers, the app group,
//   the shared Keychain access group, the Spotlight domain, background task
//   identifiers, and the Keychain services that existing items are keyed by.
//
// Normalisation: values are dot-separated and lowercase, apart from the
// camelCase segments of the preference keys (see `Preferences`). Most begin
// with a root; the plain names (folders, files, the URL scheme, the Bonjour
// type) and `Apple.appGroup`, which begins `group.`, do not. Reverse-domain
// values are hyphen-free except for stored vendor Keychain identifiers.
// `Fixtures/product_identity.json` lists every value, and the conformance test
// pins the constants to it. No test or tool scans for a stray root literal
// outside this library; only a reader of the diff catches a new spelling.
//
// Apple reads bundle identifiers, the app group and the Bonjour service type
// from `project.yml` and the entitlements as literals; `Apple` mirrors them
// so code refers to them by name, and the fixture pins the mirror.

public enum MootProductIdentity {

    /// `com.mootx01`: the product's own name for itself.
    public static let productRoot = "com.mootx01"

    /// `com.codedaptive.mootx01`: the name Apple knows the product by.
    public static let vendorRoot = "com.codedaptive.mootx01"

    /// `<productRoot>.<suffix>`.
    static func product(_ suffix: String) -> String { "\(productRoot).\(suffix)" }

    /// `<vendorRoot>.<suffix>`.
    static func vendor(_ suffix: String) -> String { "\(vendorRoot).\(suffix)" }
}
