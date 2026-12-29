// MootProductIdentity+InstalledShare.swift — the installed share/ location and its model directories.

import Foundation

extension MootProductIdentity {

    // MARK: Installed share

    /// The installed `share/` location and the model directories under it:
    /// the one resolver the span encoder, the cross encoder and the NuExtract
    /// fact extractor use from every surface (the CLI, the serve, the daemon
    /// provider bundle), the place the install routine writes the required
    /// models, and the configured models directory `mootx01 models install`
    /// writes. Packages located by their own settings keys (the KGF finder,
    /// judge, lattice and recall-compression packages) do not use it.
    ///
    /// An install puts the executables in one directory (`~/.mootx01/bin` by
    /// default, `MOOTX01_INSTALL_DIR` or a package manager's prefix otherwise)
    /// and the shared data beside it, `<install dir>/../share/mootx01`. The
    /// daemon provider is an app bundle inside that directory
    /// (`<install dir>/Mootx01DaemonProvider.app/Contents/MacOS/<exe>`), so
    /// its install directory is the one holding the `.app`, never a directory
    /// inside the bundle: a bundle carries no `share/` of its own, and a model
    /// found there would be one no install routine verified.
    public enum InstalledShare {
        /// The absolute install directory of the executable at `executableURL`.
        /// An absolute path is taken as given, even in a URL with a base; a
        /// relative one joins its base's directory as Foundation resolves it (for
        /// `URL(fileURLWithPath:)`, the working directory when built). With no
        /// base, a relative path joins the process working directory read at the
        /// call; an empty reference names that directory. Links
        /// resolve before any `..` is folded, so a launcher such as
        /// `~/.local/bin/mootx01` (a link to the placed binary) answers the
        /// placed binary's directory; a path that does not exist has its
        /// `.` and `..` folded lexically.
        /// An executable at `<X>.app/Contents/MacOS/<exe>` answers the
        /// directory holding `<X>.app`; any other executable, its own directory.
        public static func installDirectory(executableURL: URL) -> URL {
            let reference = executableURL.relativePath
            var inputPath = reference
            if !reference.hasPrefix("/") {
                if let base = executableURL.baseURL?.path(percentEncoded: false) {
                    // Foundation's resolution (RFC 3986 § 5.2.2-5.2.3) without its `..` fold:
                    // an empty reference is the base, any other joins the base up to its last `/`.
                    let directory = base.lastIndex(of: "/").map { String(base[...$0]) } ?? ""
                    inputPath = reference.isEmpty ? base : directory + reference
                } else {
                    let cwd = FileManager.default.currentDirectoryPath
                    inputPath = reference.isEmpty ? cwd : cwd + "/" + reference
                }
            }
            // Foundation's resolvingSymlinksInPath/standardizedFileURL can strip
            // /private on macOS. Keep realpath's spelling to match Rust canonicalize.
            let resolved = inputPath.withCString { path -> URL? in
                guard let canonical = realpath(path, nil) else { return nil }
                defer { free(canonical) }
                return URL(fileURLWithPath: String(cString: canonical))
            }
            let executable: URL
            if let resolved {
                executable = resolved
            } else {
                // A missing leaf folds only the joined input, never existing parents.
                var components: [Substring] = []
                for component in inputPath.split(separator: "/") {
                    if component == "." { continue }
                    if component == ".." {
                        if !components.isEmpty { components.removeLast() }
                    } else {
                        components.append(component)
                    }
                }
                executable = URL(fileURLWithPath: "/" + components.joined(separator: "/"))
            }
            let macOS = executable.deletingLastPathComponent()
            let contents = macOS.deletingLastPathComponent()
            let bundle = contents.deletingLastPathComponent()
            if macOS.lastPathComponent == "MacOS", contents.lastPathComponent == "Contents",
               bundle.pathExtension == "app" {
                return bundle.deletingLastPathComponent()
            }
            return macOS
        }

        /// The mootai executable an install places beside the product's
        /// executables, `<install dir>/mootai`: the model worker program
        /// (MODELRUNTIMEKIT_SPEC § "The model worker program, mootai") every
        /// product process runs its models in. Because the daemon provider
        /// bundle resolves to the directory holding its `.app`, the daemon
        /// provider and the CLI resolve the same mootai.
        public static func mootaiExecutable(executableURL: URL) -> URL {
            installDirectory(executableURL: executableURL).appendingPathComponent("mootai", isDirectory: false)
        }

        /// The installed share directory, `<install dir>/../share/mootx01`.
        public static func shareDirectory(executableURL: URL) -> URL {
            installDirectory(executableURL: executableURL).deletingLastPathComponent()
                .appendingPathComponent("share", isDirectory: true)
                .appendingPathComponent("mootx01", isDirectory: true)
        }

        /// The installed models directory, `<share>/models`, where the install
        /// routine places the required models (`distribution/required-models.tsv`).
        public static func modelsDirectory(executableURL: URL) -> URL {
            shareDirectory(executableURL: executableURL).appendingPathComponent("models", isDirectory: true)
        }

        /// The configured models directory, `<configuration dir>/models`, where
        /// `mootx01 models install` places packages; it precedes the installed
        /// share.
        public static func configuredModelsDirectory(configurationDirectory: URL) -> URL {
            configurationDirectory.appendingPathComponent("models", isDirectory: true)
        }

        /// One configured model directory, `<configuration dir>/models/<id>`.
        public static func configuredModelDirectory(modelID: String, configurationDirectory: URL) -> URL {
            configuredModelsDirectory(configurationDirectory: configurationDirectory)
                .appendingPathComponent(modelID, isDirectory: true)
        }

        /// The model directories to search for `modelID`, in order: the
        /// configured directory, then the installed share's (when an executable
        /// is known). The caller checks each for the files its runtime needs and
        /// takes the first that has them; none means the model is missing.
        public static func modelSearchDirectories(modelID: String, configurationDirectory: URL,
                                                  executableURL: URL?) -> [URL] {
            var directories = [configuredModelDirectory(modelID: modelID, configurationDirectory: configurationDirectory)]
            if let executableURL {
                directories.append(modelsDirectory(executableURL: executableURL)
                    .appendingPathComponent(modelID, isDirectory: true))
            }
            return directories
        }

        /// The running executable, from the bundle metadata (an absolute path
        /// for a command-line tool and for an app bundle alike); nil when it is
        /// unknown.
        public static var currentExecutableURL: URL? { Bundle.main.executableURL }
    }
}
