#!/bin/sh
set -u

ROOT="$(cd "$(dirname "$0")" && pwd)"
INSTALL_SH="${1:-$ROOT/install.sh}"
SCRATCH="$(mktemp -d)"
trap 'rm -rf "$SCRATCH"' EXIT
unset SUDO_USER
TARBALL="mootx01-v9.9.9-linux-x86_64.tar.gz"
NL='
'
PASSED=0
FAILED=0
pass() { printf '%s\n' "ok   $*"; PASSED=$((PASSED + 1)); }
fail() { printf '%s\n' "FAIL $*" >&2; FAILED=$((FAILED + 1)); }
expect() { if [ "$2" = "$3" ]; then pass "$1"; else fail "$1: expected [$3], got [$2]"; fi; }

STUBS="$SCRATCH/stubs"
mkdir -p "$STUBS"
cat > "$STUBS/curl" <<'STUB'
#!/bin/sh
url=""; out=""
while [ $# -gt 0 ]; do
  case "$1" in
    -o) out="$2"; shift 2 ;;
    -w) shift 2 ;;
    http*) url="$1"; shift ;;
    *) shift ;;
  esac
done
case "$url" in
  */releases/download/v9.9.9/*) cp "$SERVE_DIR/${url##*/}" "$out" ;;
  *) exit 22 ;;
esac
STUB
cat > "$STUBS/uname" <<'STUB'
#!/bin/sh
case "$1" in -m) echo x86_64 ;; *) echo Linux ;; esac
STUB
printf '#!/bin/sh\nexit 0\n' > "$STUBS/minisign"
chmod +x "$STUBS"/*

sha256() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi | awk '{print $1}'; }

make_case() {
  dir="$SCRATCH/$1"
  a="$dir/archive"
  mkdir -p "$a/share/mootx01/models/selftest-model" "$dir/serve" "$dir/home" "$dir/distribution" "$dir/outside"
  printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "$LOG_DIR/mootx01.log"\n' > "$a/mootx01"
  chmod +x "$a/mootx01"
  printf 'vocab' > "$a/share/mootx01/models/selftest-model/vocab.txt"
  if [ "$2" = liblink ]; then
    ln -s "$dir/outside" "$a/lib"
  else
    mkdir -p "$a/lib/sub"
    printf 'ort' > "$a/lib/libonnxruntime.so.1.30.0"
    case "$2" in
      kept)
        ln -s libonnxruntime.so.1.30.0 "$a/lib/libonnxruntime.so"
        ln -s libmissing.so.1 "$a/lib/libdangling.so"
        ln -s ../libonnxruntime.so.1.30.0 "$a/lib/sub/libup.so" ;;
      abs) ln -s /etc/passwd "$a/lib/libonnxruntime.so" ;;
      escape) ln -s ../mootx01 "$a/lib/libonnxruntime.so" ;;
      deepescape) ln -s ../../mootx01 "$a/lib/sub/libonnxruntime.so" ;;
      dirlink) ln -s sub "$a/lib/libonnxruntime.so" ;;
      newline) ln -s "libonnxruntime.so.1.30.0${NL}x" "$a/lib/libonnxruntime.so" ;;
    esac
  fi
  case "$2" in
    hardlink|fifo|chardev|under|underfold|tarparent|arrow)
      python3 -I - "$dir/serve/$TARBALL" "$a" "$dir/outside" "$2" <<'PY' ;;
import io, sys, tarfile
out, staged, outside, kind = sys.argv[1:]
data = b"ort"
def member(name, kind, linkname=""):
    info = tarfile.TarInfo(name)
    info.type, info.linkname, info.mode = kind, linkname, 0o755
    info.size = len(data) if kind == tarfile.REGTYPE else 0
    return info
extra = {
    "hardlink": [("lib/libonnxruntime.so", tarfile.LNKTYPE, "lib/libonnxruntime.so.1.30.0")],
    "fifo": [("lib/fifo", tarfile.FIFOTYPE, "")],
    "chardev": [("lib/tty", tarfile.CHRTYPE, "")],
    "under": [("lib/x", tarfile.SYMTYPE, "."), ("lib/x/evil", tarfile.REGTYPE, "")],
    "underfold": [("lib/X", tarfile.SYMTYPE, "."), ("lib/x/evil", tarfile.REGTYPE, "")],
    "tarparent": [("lib/sub", tarfile.SYMTYPE, outside), ("lib/sub/pwned", tarfile.REGTYPE, "")],
    "arrow": [("lib/libonnxruntime.so", tarfile.SYMTYPE, "a -> b")],
}[kind]
with tarfile.open(out, "w:gz") as tar:
    tar.add(staged + "/mootx01", "mootx01")
    tar.add(staged + "/share", "share")
    tar.addfile(member("lib", tarfile.DIRTYPE))
    tar.addfile(member("lib/libonnxruntime.so.1.30.0", tarfile.REGTYPE), io.BytesIO(data))
    for name, type_, linkname in extra:
        info = member(name, type_, linkname)
        tar.addfile(info, io.BytesIO(data) if type_ == tarfile.REGTYPE else None)
PY
    *) (cd "$a" && COPYFILE_DISABLE=1 tar -czf "$dir/serve/$TARBALL" mootx01 lib share) ;;
  esac
  printf '%s  %s\n' "$(sha256 "$dir/serve/$TARBALL")" "$TARBALL" > "$dir/serve/checksums.txt"
  : > "$dir/serve/checksums.txt.minisig"
  printf 'untrusted comment: selftest key\nRWQselftestkey\n' > "$dir/distribution/minisign.pub"
  printf 'selftest-model\tlinux\tmodels-selftest\tselftest.tar.gz\t%s\tvocab.txt=%s\n' \
    "$(sha256 "$dir/serve/$TARBALL")" "$(sha256 "$a/share/mootx01/models/selftest-model/vocab.txt")" \
    > "$dir/distribution/required-models.tsv"
  cp "$INSTALL_SH" "$dir/install.sh"
}

run_case() {
  dir="$SCRATCH/$1"
  make_case "$1" "$2" || { fail "$1: scratch setup failed"; return; }
  status=0
  PATH="$STUBS:$PATH" HOME="$dir/home" SERVE_DIR="$dir/serve" LOG_DIR="$dir" MOOTX01_VERSION=v9.9.9 \
    MOOTX01_INSTALL_DIR="$dir/prefix/bin" MOOTX01_BIN_DIR="$dir/bin" \
    sh "$dir/install.sh" > "$dir/out" 2> "$dir/err" || status=$?
}

run_case kept kept
expect "kept: install exits 0" "$status" 0
expect "kept: the versioned link is kept" "$(readlink "$SCRATCH/kept/prefix/lib/libonnxruntime.so")" "libonnxruntime.so.1.30.0"
expect "kept: the dangling in-tree link is kept" "$(readlink "$SCRATCH/kept/prefix/lib/libdangling.so")" "libmissing.so.1"
expect "kept: the link one folder down that climbs back into lib is kept" \
  "$(readlink "$SCRATCH/kept/prefix/lib/sub/libup.so")" "../libonnxruntime.so.1.30.0"
expect "kept: the ONNX Runtime setting is called with the installed lib" "$(cat "$SCRATCH/kept/mootx01.log" 2>/dev/null)" \
  "models ort-library $SCRATCH/kept/prefix/lib/libonnxruntime.so"

expect_refused() {
  run_case "$1" "$1"
  expect "$1: install exits 1" "$status" 1
  if grep -qF "$2" "$SCRATCH/$1/err"; then
    pass "$1: stderr says $2"
  else
    fail "$1: no refusal on stderr: $(cat "$SCRATCH/$1/err")"
  fi
  if [ -e "$SCRATCH/$1/prefix" ]; then fail "$1: something was copied to the prefix"; else pass "$1: nothing copied"; fi
  expect "$1: the outside folder is untouched" "$(ls -A "$SCRATCH/$1/outside")" ""
}

for kind in abs escape deepescape dirlink newline liblink; do
  expect_refused "$kind" "archive rejected: unsafe link"
done

for kind in hardlink fifo chardev under underfold tarparent arrow; do
  expect_refused "$kind" "archive rejected: unsafe link member"
done

printf '%s passed, %s failed\n' "$PASSED" "$FAILED"
[ "$FAILED" -eq 0 ]
