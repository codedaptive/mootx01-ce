import json
import subprocess

from persistencekit.locate_program import locate_program
from persistencekit.storage_error import StorageError


def run_program(request: dict, program: str | None = None) -> dict:
    completed = subprocess.run(
        [program or locate_program()],
        input=json.dumps(request),
        capture_output=True,
        text=True,
    )
    if completed.returncode not in (0, 1):
        raise RuntimeError(f"persistencekit exited {completed.returncode}: {completed.stderr}")
    try:
        answer = json.loads(completed.stdout)
        if completed.returncode == 0:
            return answer["result"]
        error = answer["error"]
        refusal = StorageError(error["case"], error["message"], error.get("version"))
    except (ValueError, KeyError, TypeError, AttributeError) as failure:
        raise RuntimeError(
            f"persistencekit exited {completed.returncode} with an unreadable answer: {completed.stderr}"
        ) from failure
    raise refusal
