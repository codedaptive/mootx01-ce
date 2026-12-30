#!/bin/sh
#
# mootx01 standalone installer.
#
# Downloads a prebuilt mootx01 binary from GitHub Releases and places it on
# your PATH. No Swift toolchain, no build tools, no clone required.
#
#   curl -fsSL https://raw.githubusercontent.com/codedaptive/mootx01-ce/stable/1.1.x/install.sh | sh
#
# Then wire it into your AI clients (interactive menu):
#   mootx01 install
#
# Upgrade:   re-run the curl command.
# Uninstall: curl -fsSL .../install.sh | sh -s -- --uninstall
#            (removes the binary + PATH symlink; run `mootx01 uninstall`
#             first to strip the MCP-client config entries.)
#
# Environment:
#   MOOTX01_VERSION      release tag to install (default: latest)
#   MOOTX01_INSTALL_DIR  binary location   (default: ~/.mootx01/bin)
#   MOOTX01_BIN_DIR      PATH symlink dir   (default: ~/.local/bin)
#
# Resolve tagged assets only from the public distribution repository.
set -eu

REPO="${MOOTX01_REPO:-codedaptive/mootx01-ce}"

# Pin the Apple trust chain and team, not a partial certificate display name.
MACOS_CODESIGN_REQUIREMENT="${MOOTX01_MACOS_CODESIGN_REQUIREMENT:-anchor apple generic and certificate leaf[subject.OU] = \"G94X5T5GK7\"}"
INSTALL_DIR="${MOOTX01_INSTALL_DIR:-$HOME/.mootx01/bin}"
BIN_DIR="${MOOTX01_BIN_DIR:-$HOME/.local/bin}"

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$BIN_DIR/mootx01" "$BIN_DIR/moot-mgr"
  rm -rf "$HOME/.mootx01"
  echo "mootx01 + moot-mgr removed ($HOME/.mootx01, $BIN_DIR/mootx01, $BIN_DIR/moot-mgr)."
  echo "MCP-client config entries are left intact; run \`mootx01 uninstall\` before this to remove them."
  exit 0
fi

# 1. Detect platform → the target string the release assets use
#    (mootx01-<version>-<os>-<arch>.tar.gz; see .github/workflows/release.yml).
os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
  Darwin) os="macos" ;;
  Linux)  os="linux" ;;
  *) echo "mootx01: unsupported OS '$os'." >&2; exit 1 ;;
esac
case "$arch" in
  arm64|aarch64) arch="arm64" ;;
  x86_64|amd64)  arch="x86_64" ;;
  *) echo "mootx01: unsupported architecture '$arch'." >&2; exit 1 ;;
esac
target="${os}-${arch}"

# Intel Macs are not built from 1.1.0 on: the release targets macOS 27, which
# Apple ships for Apple silicon alone, so no macos-x86_64 asset exists. Say so
# here rather than letting the download step fail on a bare 404.
if [ "$os" = "macos" ] && [ "$arch" = "x86_64" ]; then
  echo "mootx01: Intel Macs are not supported from 1.1.0 onward; macOS builds require macOS 27 on Apple silicon." >&2
  exit 1
fi

# Linux/Windows ship the Rust `mootx01` vertical, which hosts the estate via
# `mootx01 serve` exactly like macOS (CI smoke-tests `serve` on Linux). The
# `moot-mgr` console ships on every platform: the Swift build on macOS and the
# headless Rust build on Linux (x86_64/arm64) and Windows. Its admin control
# channel is a Unix-domain socket on Unix and a named pipe on Windows.

# Calculate and verify release checksums before extracting downloaded archives.

sha256_file() {
  # Compute a SHA-256 hex digest for the given file. Tries sha256sum (Linux)
  # and then shasum -a 256 (macOS). Fails closed — aborts if neither is found,
  # rather than proceeding with an unverified binary.
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    echo "mootx01: sha256sum or shasum is required to verify release integrity." >&2
    exit 1
  fi
}

verify_checksum() {
  # Verify $1 (a downloaded file) against the expected SHA-256 recorded in
  # $2 (checksums.txt) under the asset name $3. Fails closed on any mismatch
  # or when the asset is absent from checksums.txt.
  file="$1"
  checksums_file="$2"
  asset_name="$3"

  expected="$(awk -v name="$asset_name" '$2 == name { print $1; found=1; exit } END { if (!found) exit 1 }' "$checksums_file")" \
    || { echo "mootx01: no checksum found for $asset_name in checksums.txt." >&2; exit 1; }
  actual="$(sha256_file "$file")"

  if [ "$actual" != "$expected" ]; then
    echo "mootx01: checksum mismatch for $asset_name." >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
  fi
}

# verify_minisign verifies a detached Ed25519 minisign signature of the
# checksums.txt file against the public key passed as the pub_key_file
# argument ($3). This provides an independent trust root beyond the TLS
# transport used to fetch the release from GitHub.
#
# The caller supplies the key file path. In curl|sh install mode the key
# is embedded in this script and written to a temp file by the call site;
# in a repo checkout the caller could supply distribution/minisign.pub directly.
# This function is agnostic about the source — it receives a file path.
#
# Fail-closed in two ways:
#   1. If the supplied key file contains the PLACEHOLDER sentinel, the
#      operator has not yet committed a real keypair. Exit non-zero.
#   2. If the `minisign` binary is not present on PATH, exit non-zero with
#      installation instructions. Do NOT skip verification — omitting it
#      would silently remove the independent trust root.
#
# Both platforms verify the archive; Apple also verifies each executable.
verify_minisign() {
  checksums_file="$1"
  sig_file="$2"
  pub_key_file="$3"

  # Guard 1: placeholder key — verification is wired but pending operator setup.
  if grep -q '^PLACEHOLDER' "$pub_key_file" 2>/dev/null; then
    echo "mootx01: minisign public key is a PLACEHOLDER — signature verification not yet active." >&2
    echo "mootx01: to activate, generate a real keypair:" >&2
    echo "  minisign -G -p distribution/minisign.pub -s /path/to/minisign.sec" >&2
    echo "mootx01: then commit distribution/minisign.pub and add MINISIGN_SECRET_KEY to GitHub secrets." >&2
    exit 1
  fi

  # Guard 2: minisign must be installed.
  if ! command -v minisign >/dev/null 2>&1; then
    echo "mootx01: minisign is required for release signature verification but was not found." >&2
    echo "mootx01: install minisign:" >&2
    echo "  Debian/Ubuntu:  apt-get install minisign" >&2
    echo "  Arch:           pacman -S minisign" >&2
    echo "  Fedora:         dnf install minisign" >&2
    echo "  Homebrew (any): brew install minisign" >&2
    echo "  From source:    https://github.com/jedisct1/minisign" >&2
    echo "mootx01: minisign verifies the Ed25519 release signature — do not bypass this check." >&2
    exit 1
  fi

  # Verify the detached signature. -V = verify, -p = public key, -m = signed file.
  # The .minisig file must be adjacent to the file it signs (standard minisign convention).
  minisign -V -p "$pub_key_file" -m "$checksums_file" -x "$sig_file" \
    || { echo "mootx01: minisign signature verification FAILED for checksums.txt." >&2; \
         echo "mootx01: the release may have been tampered with — do not proceed." >&2; exit 1; }
}

# 2. Resolve the version. Use the releases/latest *web* redirect (no API rate
#    limit) and fall back to the API. Matches codegraph's approach.
version="${MOOTX01_VERSION:-}"
if [ -z "$version" ]; then
  version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" \
    | sed -n 's#.*/releases/tag/##p' | tr -d '\r')"
fi
if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
fi
[ -n "$version" ] || { echo "mootx01: could not resolve latest version; set MOOTX01_VERSION (e.g. MOOTX01_VERSION=v1.0.0)." >&2; exit 1; }
# Stable versions and 1.2 beta/RC versions use v-prefixed tags. Keep other
# qualified inputs literal: some release tags have no leading v.
case "$version" in
  1.2.*-beta-* | 1.2.*-rc*) version="v$version" ;;
  v* | *-*) ;;
  *) version="v$version" ;;
esac

# 3. Download the archive, checksums.txt, and the detached minisign signature.
#    Verification order (fail closed at each step before proceeding to the next):
#      1. SHA-256 checksum — verifies asset integrity against checksums.txt.
#      2. minisign Ed25519 signature — verifies checksums.txt against the
#         project's signing key. macOS also verifies Developer ID signatures.
#      3. Extraction.
asset="mootx01-${version}-${target}.tar.gz"
url="https://github.com/$REPO/releases/download/$version/$asset"
checksums_url="https://github.com/$REPO/releases/download/$version/checksums.txt"
echo "Installing mootx01 $version ($target)..."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$url" -o "$tmp/mootx01.tar.gz" || { echo "mootx01: download failed: $url" >&2; exit 1; }
curl -fsSL "$checksums_url" -o "$tmp/checksums.txt" || { echo "mootx01: download failed: $checksums_url" >&2; exit 1; }
# Download the detached minisign signature for checksums.txt. The .minisig file
# is produced during release by signing checksums.txt with the project's
# Ed25519 key (see .github/workflows/release.yml — requires MINISIGN_SECRET_KEY secret).
checksums_sig_url="https://github.com/$REPO/releases/download/$version/checksums.txt.minisig"
curl -fsSL "$checksums_sig_url" -o "$tmp/checksums.txt.minisig" \
  || { echo "mootx01: download failed: $checksums_sig_url" >&2; exit 1; }

# Step 1: SHA-256 checksum — verifies asset integrity against checksums.txt.
verify_checksum "$tmp/mootx01.tar.gz" "$tmp/checksums.txt" "$asset"

# Step 2: minisign Ed25519 signature verification — every platform.
#
# This was Linux-only while the installer placed nothing but the two Mach-O
# executables: Developer ID and Gatekeeper authenticate exactly those, so the
# archive signature added nothing on macOS. It places share/mootx01/models
# now, and no code signature covers a data file — an attacker able to replace
# release assets can serve a matching checksums.txt and swap the encoder or
# tokenizer while the signed executables stay untouched. Authenticating
# checksums.txt is what makes the tarball hash it carries mean anything.
#
# The public key is embedded here directly rather than resolved from a
# repository path. In the documented install mode (`curl ... | sh`) $0 is
# the shell binary, so `dirname "$0"` yields a system directory (e.g. /bin)
# and a path-relative lookup would fail — there is no repo checkout.
# Embedding the key keeps the trust anchor intact for all install modes.
#
# Key ID: BC4D1E6ABCB5B788
# Source: distribution/minisign.pub in codedaptive/mootx01-ce at build time.
_pub_key="$tmp/minisign.pub"
printf 'untrusted comment: minisign public key BC4D1E6ABCB5B788\nRWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12\n' \
  > "$_pub_key"
verify_minisign "$tmp/checksums.txt" "$tmp/checksums.txt.minisig" "$_pub_key"

# validate_archive_members preflights every member path in a tar archive before
# extraction. Rejects any member whose path is absolute (starts with /) or
# contains a parent-directory component (..). These are the two path-traversal
# forms ("zip-slip") that would let a compromised archive write outside the
# extraction directory. Matches the containment semantics used in the Swift
# validateTarballMembers and Rust validate_tarball_members upgrade paths.
validate_archive_members() {
  archive="$1"
  bad_member=""
  # List members to a temp file and read from it, rather than a `< <(...)`
  # process substitution (bash-only — this script runs under /bin/sh). Reading
  # from a file keeps the loop in the current shell so `bad_member` persists
  # (a `tar | while` pipe would run the loop in a subshell and lose it).
  members_list="$(mktemp)"
  tar -tzf "${archive}" > "${members_list}"
  while IFS= read -r member; do
    case "${member}" in
      /*) bad_member="${member}"; break ;;
    esac
    save_IFS="$IFS"
    IFS='/'
    # shellcheck disable=SC2086
    set -- ${member}
    IFS="$save_IFS"
    for component; do
      if [ "${component}" = ".." ]; then
        bad_member="${member}"; break 2
      fi
    done
  done < "${members_list}"
  rm -f "${members_list}"
  if [ -n "${bad_member}" ]; then
    echo "mootx01: archive rejected: unsafe member path '${bad_member}'." >&2
    echo "mootx01: member contains an absolute path or '..' component (zip-slip prevention)." >&2
    exit 1
  fi
}

# Check archive paths before extraction. Version-specific product and model
# requirements are checked below before installing the corresponding files.
validate_archive_members "$tmp/mootx01.tar.gz"
tar -xzf "$tmp/mootx01.tar.gz" -C "$tmp"
[ -f "$tmp/mootx01" ] || { echo "mootx01: archive did not contain the expected binary." >&2; exit 1; }

# 4. Place the binaries and put wrapper scripts for them onto PATH (same
#    layout `mootx01 install` uses, so curl-install and source-install
#    converge).
#
# The PATH entry is an exec WRAPPER, not a symlink: the Swift runtime
# resolves each Bundle.module target's SPM resource bundle
# (<Target>_<Target>.bundle) from the directory of the path the binary was
# INVOKED as, without following a symlink at that path. A symlinked
# ~/.local/bin/mootx01 therefore looks for the bundles in ~/.local/bin,
# finds nothing, and fatalErrors on the first resource touch (the v1.0.9
# installed-CLI crash: `serve` booted, any classify/search path died).
# `exec` of the real path makes the install dir the lookup root. Mirrors
# Installer.writePathWrapper in MootInstallerCore — keep the two in step.
write_path_wrapper() {
  _target="$1"; _entry="$2"
  rm -f "$_entry"
  cat > "$_entry" <<WRAP
#!/bin/sh
# mootx01 PATH wrapper — exec the real binary from its install dir so
# SPM resource bundles (<Target>_<Target>.bundle) resolve beside the
# executable. A symlink here breaks that lookup. Written by install.sh;
# Installer.writePathWrapper writes the same shape.
exec "$_target" "\$@"
WRAP
  chmod 0755 "$_entry"
}

# macOS: verify the Developer ID signature and the pinned publisher identity,
# and that Gatekeeper accepts the binary, BEFORE placing it. The quarantine
# xattr set further down makes Gatekeeper assess on first run; this check
# refuses a wrong-publisher binary before it ever reaches the install dir.
verify_macos_binary() {
  binary="$1"
  name="$2"
  codesign --verify --deep --strict --test-requirement="=$MACOS_CODESIGN_REQUIREMENT" "$binary" \
    || { echo "mootx01: codesign verification failed for $name binary or signer identity." >&2; exit 1; }
  # A bare Mach-O is not an app bundle; assess its notarized primary signature.
  spctl --assess --type open --context context:primary-signature "$binary" \
    || { echo "mootx01: Gatekeeper assessment failed for $name binary." >&2; exit 1; }
}

# The worker and runtime are mandatory from 1.2. Earlier releases remain
# installable by explicit tag while the default stable channel is still 1.1.
case "$version" in v1.0.*|v1.1.*|1.0.*|1.1.*) worker=0 ;; *) worker=1 ;; esac
if [ "$worker" -eq 1 ]; then
  for product in mootai moot-mgr; do
    [ -f "$tmp/$product" ] && [ ! -L "$tmp/$product" ] || { echo "Missing $product" >&2; exit 1; }
  done
  [ -s "$tmp/share/mootx01/models/SHA256SUMS" ] || { echo 'Missing model checksums' >&2; exit 1; }
  if [ "$os" = linux ]; then
    [ ! -L "$tmp/lib" ] && [ -f "$tmp/lib/libonnxruntime.so" ] || { echo 'Missing runtime' >&2; exit 1; }
    # The loader and SONAME must resolve to the same versioned sibling.
    [ -L "$tmp/lib/libonnxruntime.so" ] && [ -L "$tmp/lib/libonnxruntime.so.1" ] &&
      [ "$(readlink "$tmp/lib/libonnxruntime.so")" = "$(readlink "$tmp/lib/libonnxruntime.so.1")" ] || {
        echo 'Invalid runtime aliases' >&2; exit 1;
      }
    # Only the two SONAME aliases may be links, and only to a sibling file.
    for entry in "$tmp/lib/"*; do
      if [ -L "$entry" ]; then
        case "${entry##*/}" in libonnxruntime.so|libonnxruntime.so.1) ;; *) exit 1 ;; esac
        target_name=$(readlink "$entry")
        case "$target_name" in */*) exit 1 ;; libonnxruntime.so.1.*) ;; *) exit 1 ;; esac
        [ ! -L "$tmp/lib/$target_name" ] && [ -f "$tmp/lib/$target_name" ] || exit 1
      else
        [ -f "$entry" ] || exit 1
      fi
    done
  fi
fi

if [ "$os" = "macos" ]; then
  if [ "$worker" -eq 1 ]; then verify_macos_binary "$tmp/mootai" mootai; fi
  verify_macos_binary "$tmp/mootx01" "mootx01"
  if [ -f "$tmp/moot-mgr" ]; then
    verify_macos_binary "$tmp/moot-mgr" "moot-mgr"
  fi
fi

mkdir -p "$INSTALL_DIR"
install -m 0755 "$tmp/mootx01" "$INSTALL_DIR/mootx01"
if [ "$worker" -eq 1 ]; then install -m 0755 "$tmp/mootai" "$INSTALL_DIR/mootai"; fi
mkdir -p "$BIN_DIR"
write_path_wrapper "$INSTALL_DIR/mootx01" "$BIN_DIR/mootx01"
echo "Installed  $INSTALL_DIR/mootx01"
echo "Wrapped    $BIN_DIR/mootx01"

# SPM resource bundles ship in the macOS (Swift) archives beside the
# binaries; place every one of them next to the installed binaries. A
# missing bundle is a hard crash on first resource use, not a degraded
# mode. The Rust (linux/windows) archives carry none — the loop is a no-op.
for _bundle in "$tmp"/*.bundle; do
  [ -e "$_bundle" ] || continue
  _bname="$(basename "$_bundle")"
  rm -rf "${INSTALL_DIR:?}/$_bname"
  cp -R "$_bundle" "$INSTALL_DIR/$_bname"
  echo "Installed  $INSTALL_DIR/$_bname"
done

# Every release archive carries share/mootx01/models/ — the recall encoder and
# the fact-extraction model — and the runtime resolves them from the share slot
# beside the install dir (<exe>/../share/mootx01/models/<id>/). Copy the whole
# share tree rather than a named model so a model added to a later release
# installs without touching this script. Their absence is a packaging defect,
# not a degraded mode: recall would come up with no encoder at all, so the
# install fails instead.
_share_src="$tmp/share"
_share_root="$(dirname "$INSTALL_DIR")"
if [ -d "$_share_src" ]; then
  mkdir -p "$_share_root/share"
  cp -R "$_share_src/." "$_share_root/share/"
  echo "Installed  $_share_root/share/mootx01/models"
else
  echo "mootx01: release archive is missing share/mootx01/models; refusing to install." >&2
  exit 1
fi

if [ "$worker" -eq 1 ]; then
  # Verify installed files against the list inside the minisigned archive.
  model_root="$_share_root/share/mootx01/models"
  while IFS=' ' read -r digest relative; do
    case "/$relative/" in *'/../'*|//*) exit 1 ;; esac
    [ -f "$model_root/$relative" ] && [ "$(sha256_file "$model_root/$relative")" = "$digest" ] || {
      echo "mootx01: invalid model file $relative" >&2; exit 1;
    }
  done < "$tmp/share/mootx01/models/SHA256SUMS"
  if [ "$os" = linux ]; then
    mkdir -p "$_share_root/lib"
    cp -RPf "$tmp/lib/"* "$_share_root/lib/"
    "$INSTALL_DIR/mootx01" models ort-library "$(cd "$_share_root/lib" && pwd)/libonnxruntime.so"
  fi
else
  # 1.0/1.1 archives use the original encoder layout.
  _model_dest="$_share_root/share/mootx01/models/arctic-embed-s-w60"
  if [ "$os" = macos ]; then _required="ArcticEmbedS.aimodel vocab.txt"; else _required="config.json tokenizer.json model.safetensors vocab.txt"; fi
  for _entry in $_required; do
    [ -e "$_model_dest/$_entry" ] || { echo "Missing $_entry" >&2; exit 1; }
  done
fi

# moot-mgr (the management & monitoring console) ships in the macOS and Linux
# archives; place it the same way whenever the extracted tree carries it.
mgr_installed=0
if [ -f "$tmp/moot-mgr" ]; then
  install -m 0755 "$tmp/moot-mgr" "$INSTALL_DIR/moot-mgr"
  write_path_wrapper "$INSTALL_DIR/moot-mgr" "$BIN_DIR/moot-mgr"
  echo "Installed  $INSTALL_DIR/moot-mgr"
  echo "Wrapped    $BIN_DIR/moot-mgr"
  mgr_installed=1
fi

# macOS Gatekeeper quarantine — set the com.apple.quarantine extended attribute
# on each installed binary so that Gatekeeper assesses the binary on first run.
#
# Archive authentication covers data; Gatekeeper separately checks the publisher.
if [ "$os" = "macos" ]; then
  # Quarantine flags field: 0083 = downloaded from internet + should require
  # Gatekeeper assessment. The timestamp is the current time in hex seconds
  # since the Unix epoch (1970-01-01 UTC) — the format the com.apple.quarantine
  # xattr stores. It is NOT CoreFoundation's 2001-01-01 epoch: writing
  # 2001-epoch seconds here (current - 978307200) makes Gatekeeper read the
  # value back as Unix seconds and report a creation date 31 years in the past
  # (e.g. 2026 shown as 1995), which looks broken to the user.
  _qts="$(printf '%x' "$(date +%s)" 2>/dev/null || echo "00000000")"
  _qval="0083;${_qts};mootx01-installer;"
  if command -v xattr >/dev/null 2>&1; then
    for _bin in "$INSTALL_DIR/mootx01" "$INSTALL_DIR/moot-mgr" "$INSTALL_DIR/mootai"; do
      if [ -f "$_bin" ]; then
        xattr -w com.apple.quarantine "$_qval" "$_bin" 2>/dev/null \
          && echo "Quarantine xattr set on $_bin (Gatekeeper will assess on first run)" \
          || echo "Note: could not set quarantine xattr on $_bin — Gatekeeper assessment skipped (non-fatal)"
      fi
    done
  else
    echo "Note: xattr not found — skipping Gatekeeper quarantine tagging (non-fatal)"
  fi
fi

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    echo ""
    echo "$BIN_DIR is not on your PATH. Add it:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
    ;;
esac

# ── PATH shadow check (MOOT-INSTALL-B; pattern from codegraph #1071) ───────
# Membership above answers "is $BIN_DIR reachable at all?". This answers the
# separate question "does something ELSE win?": PATH order decides which
# executable runs, so a stale copy earlier on PATH (an old install dir,
# Homebrew, a prior custom MOOTX01_BIN_DIR) silently shadows the copy just
# installed and `mootx01 --version` disagrees with what this script placed.
# One IFS-split walk per name; first hit is the winner. String comparison
# against "$BIN_DIR/<name>" is deliberate — matching the reference
# implementation — so a duplicate PATH spelling of the same directory
# (trailing slash, symlinked alias) warns rather than passes silently.

# First executable named $1 in PATH order, or empty when none resolves.
path_winner() {
  _pw_name="$1"
  _pw_saved_ifs="$IFS"
  IFS=:
  for _pw_dir in $PATH; do
    # Empty components mean "current directory" historically; skip them —
    # an installer must not report cwd-relative winners.
    [ -n "$_pw_dir" ] || continue
    if [ -f "$_pw_dir/$_pw_name" ] && [ -x "$_pw_dir/$_pw_name" ]; then
      IFS="$_pw_saved_ifs"
      printf '%s\n' "$_pw_dir/$_pw_name"
      return 0
    fi
  done
  IFS="$_pw_saved_ifs"
  return 0
}

# Warn when the PATH winner for $1 is not the copy this script installed.
warn_if_shadowed() {
  _ws_name="$1"
  _ws_winner="$(path_winner "$_ws_name")"
  if [ -n "$_ws_winner" ] && [ "$_ws_winner" != "$BIN_DIR/$_ws_name" ]; then
    echo ""
    echo "WARNING: another $_ws_name on your PATH shadows this install:"
    echo "  shadowing copy: $_ws_winner"
    echo "  this install:   $BIN_DIR/$_ws_name"
    echo "Running \`$_ws_name\` by name will use the shadowing copy, not the one"
    echo "just installed. Fix: remove the other copy"
    echo "  rm \"$_ws_winner\""
    echo "or put $BIN_DIR first on your PATH."
  fi
}

warn_if_shadowed "mootx01"
if [ "$mgr_installed" = "1" ]; then
  warn_if_shadowed "moot-mgr"
fi
echo ""
echo "Next: wire mootx01 into your AI clients (interactive menu):"
echo "  mootx01 install"
echo ""
echo "Vault (import/export to disk) is ON by default. For a more secure position:"
echo "  mootx01 install --vault-off   # disables import/export"
if [ "$mgr_installed" = "1" ]; then
  echo ""
  if [ "$os" = "macos" ]; then
    svc="a launchd service"
  else
    svc="a systemd-user service"
  fi
  echo "Management console: \`mootx01 install\` registers moot-mgr as $svc"
  echo "(starts now, restarts at login) — dashboard at http://127.0.0.1:4200."
  echo "Or run it yourself any time with \`moot-mgr serve\`."
fi
