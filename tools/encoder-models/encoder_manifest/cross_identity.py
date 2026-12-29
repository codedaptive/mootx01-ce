from __future__ import annotations

import argparse
from typing import Any


def cross_identity(args: argparse.Namespace) -> dict[str, Any]:
    """The identity fields a cross-encoder manifest must match."""
    return {
        "kind": "cross_encoder",
        "model_id": args.model_id,
        "model_version": args.revision,
        "max_sequence": args.max_sequence,
        "pool": args.pool,
        "head": args.head,
        "spans": args.spans,
        "rrf_k": args.rrf_k,
    }
