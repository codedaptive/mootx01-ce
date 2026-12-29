# distribution/: Platform Installer Resources

Resources consumed by the CI release pipeline to build native OS installers
alongside the existing curl-pipe and Homebrew install paths.

## macOS (.pkg)

`distribution/macos/` contains:

- `distribution.xml`: productbuild distribution descriptor (welcome → license → install)
- `build-pkg.sh`: assembles the .pkg from pre-built binaries + the setup assistant
- `Info.plist`: app bundle metadata for the setup assistant
- `scripts/postinstall`: copies `bin/` and the setup app to `~/.mootx01` and writes the PATH entries `~/.local/bin/mootx01` and `moot-mgr` as exec wrappers of the binaries in `~/.mootx01/bin`, as the
  installing user; reloads the resident services and launches the setup assistant
- `resources/`: HTML panels shown in the macOS Installer.app UI

The .pkg installs to `~/.mootx01/` (user-scoped, no admin elevation for file
placement). The postinstall script runs as root, but every write into the user's home runs
as the installing user (`sudo -u`); root writes nothing there and runs no chown there.
After file placement, it launches the Mootx01 Setup assistant
(`apps/Mootx01-Setup/`) which detects installed AI clients and lets the user
choose which ones to wire: a GUI projection of the same `mootx01 install`
flow the terminal users see.

Signing requires two certificates:
- **Developer ID Application** (existing): codesigns the setup assistant binary
- **Developer ID Installer** (new): signs the .pkg itself via `productsign`

Notarization uses the existing `notarytool` + API key pipeline.

## Windows (Inno Setup)

`distribution/windows/` contains:

- `mootx01-setup.iss`: Inno Setup 6 script

Produces a single `mootx01-<version>-windows-<arch>-setup.exe` that places
binaries in `MOOTX01_INSTALL_DIR` when that variable is set and not empty,
else `%USERPROFILE%\.mootx01\bin`, adds the directory to the user PATH,
takes an earlier install's `%LOCALAPPDATA%\Programs\mootx01` off it (its old
files stay; Setup names them as folders you can remove), and runs
`mootx01 install` as a post-install step for interactive client wiring.
Before it removes anything, the uninstaller runs `mootx01 uninstall --yes`.
If that command exits non-zero or cannot start, the uninstall stops with a
message naming the exit code or the error, and nothing is removed: the
binaries, `%USERPROFILE%\.mootx01` and the PATH entry all stay. Run
`mootx01 uninstall --yes` in a terminal to see why, then uninstall again. If
`mootx01.exe` is missing, the uninstaller warns that AI client wiring and
scheduled tasks were not cleaned up, and goes on. A completed uninstall takes
the install directory off the user PATH and keeps the estate data directory.
It removes the whole `%USERPROFILE%\.mootx01` folder in every layout: the
binaries, `share\`, `lib\`, the feature settings in `features.env` and the
codex-memory state. From a custom directory it removes only the files Setup
placed there, and that directory and its `share\` and `lib\` siblings only
when empty; a custom directory outside `%USERPROFILE%\.mootx01` keeps
everything Setup did not place.

On the public release lane (the only lane that publishes Windows
builds) the two executables and the setup EXE are Authenticode-signed with
Azure Artifact Signing, and that lane refuses to ship an unsigned Windows
build; `windows/SIGNING.md` is the runbook. The development repository is not
tagged for public releases: its `release.yml` builds Windows assets for
internal use without Authenticode signing, by design, and its download page
carries the SmartScreen disclaimer. Every release also publishes
`checksums.txt` and its minisign signature (`checksums.txt.minisig`, verified
against `distribution/minisign.pub`). macOS `.pkg` installers are signed with
Developer ID Installer and notarized, and the release fails closed if that
identity is absent.

## Model notices

`THIRD_PARTY_MODEL_NOTICES.txt` lists the third-party models MOOTx01 requires
or publishes, and the opt-in ones a user supplies, each with its source, licence
text and, where one is pinned, Hugging Face revision.
The release build and `tools/encoder-models/fetch-release.sh --required` place
it at `share/mootx01/models/THIRD_PARTY_MODEL_NOTICES.txt`.
The macOS `.pkg` carries it at `bin/share/mootx01/models/` in its payload,
which postinstall copies with `bin/` to `~/.mootx01/bin/`; `mootx01 install` then places it beside the required
models. `macos/build-pkg.sh` refuses to build without it.
