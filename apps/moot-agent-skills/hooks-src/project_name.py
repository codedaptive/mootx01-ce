import os
import subprocess


def project_name(cwd):
    """Basename of the git top level for `cwd`, falling back to the basename
    of `cwd` itself, or `unknown-project` when no cwd was given. Never raises;
    a missing git or a non-repo cwd is the fallback, not an error."""
    cwd = str(cwd or "")
    if not cwd:
        return "unknown-project"
    try:
        result = subprocess.run(
            ["git", "-C", cwd, "rev-parse", "--show-toplevel"],
            capture_output=True, text=True, timeout=2, check=False)
        top = result.stdout.strip() if result.returncode == 0 else ""
    except Exception:
        top = ""
    name = os.path.basename(top.rstrip("/\\")) if top else ""
    if not name:
        name = os.path.basename(os.path.abspath(cwd).rstrip("/\\"))
    return name or "unknown-project"
