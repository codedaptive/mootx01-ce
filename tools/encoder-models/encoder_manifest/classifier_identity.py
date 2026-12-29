from __future__ import annotations

import argparse
from typing import Any


def classifier_identity(args: argparse.Namespace) -> dict[str, Any]:
    return {"kind": "classifier", "model_id": args.model_id, "model_version": args.revision}
