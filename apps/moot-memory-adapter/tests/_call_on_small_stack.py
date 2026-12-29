"""Runs a call on a small thread stack for the deep-nesting client-contract tests (not collected by pytest)."""

import threading

_DEEP_STACK_BYTES = 6 * 1024 * 1024


def _call_on_small_stack(fn, *args):
    """Call fn on a 6 MiB stack and re-raise worker exceptions in the caller.

    threading.stack_size is process-wide and applies to threads created while
    set, so restore it right after the worker starts. The worker waits on go
    until then, so the stub's per-request handlers use the normal stack.
    Re-raising even RecursionError lets failures reach the test.
    """
    outcome = {}
    go = threading.Event()

    def run():
        go.wait()
        try:
            outcome["result"] = fn(*args)
        except BaseException as exc:
            outcome["error"] = exc

    old = threading.stack_size(_DEEP_STACK_BYTES)
    try:
        worker = threading.Thread(target=run)
        worker.start()
    finally:
        # Restore the process-wide setting before go releases requests to the stub.
        threading.stack_size(old)
    go.set()
    worker.join()
    if "error" in outcome:
        raise outcome["error"]
    return outcome["result"]
