import json
import sys


def read_stdin():
    try:
        return json.load(sys.stdin)
    except Exception:
        return {}
