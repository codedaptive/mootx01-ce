// PlatformDefaultTests.swift
//
// InstallKeyBackup.platformDefault(home:) (R-12 K-9).
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]PlatformDefaultTests/"
//
// platformDefault(home:) arguments are values only and touch nothing. No test reads
// HOME or calls the no-argument platformDefault() that reads HOME from the
// environment; nothing calls a Keychain API.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

@Suite("InstallKeyBackup.platformDefault (R-12 K-9)")
struct PlatformDefaultTests {

    @Test("no HOME: loud installKeyUnavailable")
    func noHome() {
        for home in [nil, ""] as [String?] {
            let error = #expect(throws: MigrationError.self) {
                try Migrator.InstallKeyBackup.platformDefault(home: home)
            }
            guard case .installKeyUnavailable = error else {
                Issue.record("expected installKeyUnavailable, got \(String(describing: error))")
                continue
            }
            // K-9: the whole text, asserted literally.
            #expect(error?.description
                == "install key at $HOME/.mootx01-key-backup is unavailable: HOME is not set, so "
                + "there is no place to keep the install key backup; set HOME to your home "
                + "directory and start again")
        }
    }

    @Test("HOME set: directory form at $HOME/.mootx01-key-backup")
    func withHome() throws {
        let backup = try Migrator.InstallKeyBackup.platformDefault(home: "/Users/example")
        guard case .directory(let folder) = backup else {
            Issue.record("expected the directory form, got \(backup)")
            return
        }
        #expect(folder.path == "/Users/example/.mootx01-key-backup")
    }

    /// A HOME that is not absolute would put the backup under the current
    /// directory, which changes with where the tool is started. Refused loudly
    /// with the existing installKeyUnavailable case; nothing is resolved.
    @Test("B HOME not absolute: installKeyUnavailable naming the value, verbatim text",
          arguments: ["relative/home", ".", "~", "./x", "home"])
    func relativeHomeRefused(_ home: String) {
        let detail = "HOME is \"\(home)\", which is not an absolute path, so the install key "
            + "backup folder would depend on the current directory; set HOME to your home "
            + "directory and start again"
        #expect(throws: MigrationError.installKeyUnavailable(
            path: "$HOME/.mootx01-key-backup", detail: detail)) {
            try Migrator.InstallKeyBackup.platformDefault(home: home)
        }
        // The user-facing sentence, asserted literally as the K-7 text is.
        let error = #expect(throws: MigrationError.self) {
            try Migrator.InstallKeyBackup.platformDefault(home: home)
        }
        #expect(error?.description
            == "install key at $HOME/.mootx01-key-backup is unavailable: " + detail)
    }

    /// B: control characters in a relative HOME are written as `\u{hex}` in the
    /// detail, so the value cannot put an escape sequence or a line break into the
    /// message. The controls are U+0000-U+001F, U+007F and U+0080-U+009F; the
    /// bidi and line-separator controls are escaped too (see
    /// `relativeHomeBidiControlsEscaped`). Every other character, non-ASCII
    /// included, is written as given. The Rust port pins the same vectors.
    @Test("B control characters in a relative HOME are escaped in the detail")
    func relativeHomeControlCharactersEscaped() {
        let vectors: [(home: String, shown: String)] = [
            ("a\u{1b}]0;x\u{7}b", #"a\u{1b}]0;x\u{7}b"#),
            ("rel\nx", #"rel\u{a}x"#),
            ("rel\tx\u{7f}\u{9b}", #"rel\u{9}x\u{7f}\u{9b}"#),
            ("rel/\u{e9}", "rel/\u{e9}"),
        ]
        for (home, shown) in vectors {
            let detail = "HOME is \"\(shown)\", which is not an absolute path, so the install key "
                + "backup folder would depend on the current directory; set HOME to your home "
                + "directory and start again"
            #expect(throws: MigrationError.installKeyUnavailable(
                path: "$HOME/.mootx01-key-backup", detail: detail)) {
                try Migrator.InstallKeyBackup.platformDefault(home: home)
            }
        }
    }

    /// F3: the bidi controls (U+200E, U+200F, U+061C, U+202A-U+202E, U+2066-U+2069)
    /// and the line separators (U+2028, U+2029) are escaped with the same
    /// `\u{hex}` form, so a relative HOME cannot reorder or break the message. The
    /// escape set is the display set in both ports. U+200D (ZWJ) and U+2010
    /// (hyphen) are outside it, so they are written as given.
    @Test("F3 relative HOME: bidi and line-separator controls are escaped in the detail")
    func relativeHomeBidiControlsEscaped() {
        let vectors: [(home: String, shown: String)] = [
            ("a\u{202E}b", #"a\u{202e}b"#),
            ("x\u{2066}y\u{2069}z\u{200F}\u{061C}", #"x\u{2066}y\u{2069}z\u{200f}\u{61c}"#),
            ("p\u{2028}q", #"p\u{2028}q"#),
            ("r\u{200D}s\u{2010}t", "r\u{200D}s\u{2010}t"),
        ]
        for (home, shown) in vectors {
            let detail = "HOME is \"\(shown)\", which is not an absolute path, so the install key "
                + "backup folder would depend on the current directory; set HOME to your home "
                + "directory and start again"
            #expect(throws: MigrationError.installKeyUnavailable(
                path: "$HOME/.mootx01-key-backup", detail: detail)) {
                try Migrator.InstallKeyBackup.platformDefault(home: home)
            }
        }
    }

    @Test("named backup folder: directory form under HOME, or the exact refusal")
    func namedFolder() throws {
        let accepted: [(folderName: String, path: String)] = [
            (".mootx01-key-backup", "/tmp/h/.mootx01-key-backup"),
            (".ccsrv-key-backup", "/tmp/h/.ccsrv-key-backup"),
        ]
        for (folderName, path) in accepted {
            let backup = try Migrator.InstallKeyBackup.platformDefault(
                home: "/tmp/h", folderName: folderName)
            guard case .directory(let folder) = backup else {
                Issue.record("expected the directory form, got \(backup)")
                continue
            }
            #expect(folder.path == path)
        }

        let refused: [(home: String?, folderName: String, path: String, detail: String)] = [
            (nil, ".ccsrv-key-backup", "$HOME/.ccsrv-key-backup",
             "HOME is not set, so there is no place to keep the install key backup; set HOME to your home directory and start again"),
            ("rel\nx", ".ccsrv-key-backup", "$HOME/.ccsrv-key-backup",
             #"HOME is "rel\u{a}x", which is not an absolute path, so the install key backup folder would depend on the current directory; set HOME to your home directory and start again"#),
            ("/tmp/h", "", "$HOME/",
             #"the install key backup folder name "" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("/tmp/h", ".", "$HOME/.",
             #"the install key backup folder name "." is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("/tmp/h", "..", "$HOME/..",
             #"the install key backup folder name ".." is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("/tmp/h", "a/b", "$HOME/a/b",
             #"the install key backup folder name "a/b" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("/tmp/h", #"a\b"#, #"$HOME/a\b"#,
             #"the install key backup folder name "a\b" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("/tmp/h", "x\u{1b}y", #"$HOME/x\u{1b}y"#,
             #"the install key backup folder name "x\u{1b}y" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("/tmp/h", "x\u{202E}y", #"$HOME/x\u{202e}y"#,
             #"the install key backup folder name "x\u{202e}y" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            (nil, "..", "$HOME/..",
             #"the install key backup folder name ".." is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
        ]
        for (home, folderName, path, detail) in refused {
            #expect(throws: MigrationError.installKeyUnavailable(path: path, detail: detail)) {
                try Migrator.InstallKeyBackup.platformDefault(home: home, folderName: folderName)
            }
        }
    }

    @Test("Moot's backup folder is the same through the home form and the product form")
    func mootsLocationUnchanged() throws {
        let backups = [
            try Migrator.InstallKeyBackup.platformDefault(home: "/tmp/h"),
            try Migrator.InstallKeyBackup.platformDefault(
                home: "/tmp/h",
                product: Migrator.InstallKeyBackupProduct(
                    folderName: ".mootx01-key-backup", registrySegment: "MOOTx01")),
        ]
        for backup in backups {
            guard case .directory(let folder) = backup else {
                Issue.record("expected the directory form, got \(backup)")
                continue
            }
            #expect(folder.path == "/tmp/h/.mootx01-key-backup")
        }
    }

    @Test("product registry segment: accepted as a single key name, or the exact refusal")
    func registrySegmentRefused() throws {
        let refused: [(segment: String, path: String, detail: String)] = [
            ("", #"Software\\InstallKeyBackup"#,
             #"the install key backup registry segment "" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            (".", #"Software\.\InstallKeyBackup"#,
             #"the install key backup registry segment "." is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("..", #"Software\..\InstallKeyBackup"#,
             #"the install key backup registry segment ".." is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("a/b", #"Software\a/b\InstallKeyBackup"#,
             #"the install key backup registry segment "a/b" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            (#"a\b"#, #"Software\a\b\InstallKeyBackup"#,
             #"the install key backup registry segment "a\b" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("x\u{1b}y", #"Software\x\u{1b}y\InstallKeyBackup"#,
             #"the install key backup registry segment "x\u{1b}y" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("x\u{202E}y", #"Software\x\u{202e}y\InstallKeyBackup"#,
             #"the install key backup registry segment "x\u{202e}y" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
        ]
        for (segment, path, detail) in refused {
            #expect(throws: MigrationError.installKeyUnavailable(path: path, detail: detail)) {
                try Migrator.InstallKeyBackup.platformDefault(
                    home: "/tmp/h",
                    product: Migrator.InstallKeyBackupProduct(
                        folderName: ".ccsrv-key-backup", registrySegment: segment))
            }
        }

        let backup = try Migrator.InstallKeyBackup.platformDefault(
            home: "/tmp/h",
            product: Migrator.InstallKeyBackupProduct(
                folderName: ".ccsrv-key-backup", registrySegment: "CCSrv"))
        guard case .directory(let folder) = backup else {
            Issue.record("expected the directory form, got \(backup)")
            return
        }
        #expect(folder.path == "/tmp/h/.ccsrv-key-backup")
    }

    @Test("product form checks the registry segment, then the folder name")
    func productChecksSegmentThenFolderName() {
        let refused: [(
            home: String?, folderName: String, segment: String, path: String, detail: String
        )] = [
            (nil, "..", "..", #"Software\..\InstallKeyBackup"#,
             #"the install key backup registry segment ".." is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
            ("/tmp/h", "a/b", "CCSrv", "$HOME/a/b",
             #"the install key backup folder name "a/b" is not a single folder name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters"#),
        ]
        for (home, folderName, segment, path, detail) in refused {
            #expect(throws: MigrationError.installKeyUnavailable(path: path, detail: detail)) {
                try Migrator.InstallKeyBackup.platformDefault(
                    home: home,
                    product: Migrator.InstallKeyBackupProduct(
                        folderName: folderName, registrySegment: segment))
            }
        }
    }
}

#endif
