"""The argument groups and identity mapping the manifest CLI (main.py) uses."""

from __future__ import annotations

import argparse
from typing import Any


def _add_classifier_record_fields(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--model-id", required=True)
    parser.add_argument("--revision", required=True)


def _add_cross_record_fields(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--model-id", required=True)
    parser.add_argument("--hf-repo", required=True)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--max-sequence", required=True, type=int)
    parser.add_argument("--pool", required=True, type=int)
    parser.add_argument("--head", required=True, type=int)
    parser.add_argument("--spans", required=True, type=int)
    parser.add_argument("--rrf-k", required=True, type=int)


def _add_record_fields(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--model-id", required=True)
    parser.add_argument("--hf-repo", required=True)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--dim", required=True, type=int)
    parser.add_argument("--pooling", required=True, choices=("mean", "cls"))
    parser.add_argument("--query-prefix", required=True)
    parser.add_argument("--doc-prefix", required=True)
    parser.add_argument("--window-words", required=True, type=int)
    parser.add_argument("--overlap-divisor", required=True, type=int)
    parser.add_argument("--max-spans", required=True, type=int)
    parser.add_argument("--max-sequence", required=True, type=int)


def _identity_from_args(args: argparse.Namespace) -> dict[str, Any]:
    return {
        "model_id": args.model_id,
        "model_version": args.revision,
        "dim": args.dim,
        "pooling": args.pooling,
        "query_prefix": args.query_prefix,
        "doc_prefix": args.doc_prefix,
        "window_words": args.window_words,
        "overlap_divisor": args.overlap_divisor,
        "max_spans": args.max_spans,
        "max_sequence": args.max_sequence,
    }
