if [ -z "$OUTPUT_ROOT" ]; then
  echo "--output-root is required; model binaries never default into the source tree" >&2
  exit 2
fi
if [ -n "$SOURCE_DIR" ] && [ "$ALLOW_NETWORK" -eq 1 ]; then
  echo "--source-dir and --allow-network are mutually exclusive" >&2
  exit 2
fi
if [ "$ONNX_ONLY" -eq 0 ] && [ -z "$SOURCE_DIR" ] && [ "$ALLOW_NETWORK" -eq 0 ]; then
  echo "provide --source-dir, or explicitly pass --allow-network" >&2
  exit 2
fi

OUTPUT_ROOT="$($PYTHON_BIN - "$OUTPUT_ROOT" "$SCRIPT_DIR" <<'PY'
import pathlib, sys
output = pathlib.Path(sys.argv[1]).expanduser()
source = pathlib.Path(sys.argv[2]).resolve()
if not output.is_absolute():
    raise SystemExit("--output-root must be absolute")
output = output.resolve()
if output == pathlib.Path(output.anchor):
    raise SystemExit("refusing a filesystem root as --output-root")
if output == source or source in output.parents:
    raise SystemExit("binary output must not be inside the pipeline source directory")
probe = output
while not probe.exists() and probe != probe.parent:
    probe = probe.parent
if any((parent / ".git").exists() for parent in (probe, *probe.parents)):
    raise SystemExit(f"binary output must not be inside a git checkout: {output}")
print(output)
PY
)"
