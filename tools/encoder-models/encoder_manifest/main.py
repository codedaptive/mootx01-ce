"""Manifest creation and fail-closed artifact verification for encoder models."""

# The docstring above is the CLI's --help description (argparse reads
# __doc__), the text `python3 manifest_tools.py --help` prints.

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Iterable

from .add_package_subcommands import add_package_subcommands
from .check_apple_vocab import check_apple_vocab
from .classifier_identity import classifier_identity
from .cli_arguments import (
    _add_classifier_record_fields,
    _add_cross_record_fields,
    _add_record_fields,
    _identity_from_args,
)
from .cross_identity import cross_identity
from .export_bar_error import ExportBarError
from .manifest_error import ManifestError
from .pack_onnx_tarball import pack_onnx_tarball
from .pack_two_asset_cli import pack_two_asset_cli
from .release_asset_id import release_asset_id
from .verify_classifier_files import verify_classifier_files
from .verify_manifest_files import verify_manifest_files


def _main(argv: Iterable[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subcommands = parser.add_subparsers(dest="command", required=True)

    verify = subcommands.add_parser("verify", help="verify exact coverage and every artifact digest")
    verify.add_argument("--manifest", required=True, type=Path)
    verify.add_argument("--root", required=True, type=Path)
    verify.add_argument("--platform", required=True, choices=("apple", "onnx"))
    _add_record_fields(verify)

    verify_cross = subcommands.add_parser(
        "verify-cross", help="verify a cross-encoder manifest's coverage, identity and digests"
    )
    verify_cross.add_argument("--manifest", required=True, type=Path)
    verify_cross.add_argument("--root", required=True, type=Path)
    verify_cross.add_argument("--platform", required=True, choices=("apple", "onnx"))
    _add_cross_record_fields(verify_cross)

    verify_classifier = subcommands.add_parser(
        "verify-classifier", help="verify a classifier manifest's coverage, identity and digests"
    )
    verify_classifier.add_argument("--manifest", required=True, type=Path)
    verify_classifier.add_argument("--root", required=True, type=Path)
    verify_classifier.add_argument("--platform", required=True, choices=("apple", "onnx"))
    _add_classifier_record_fields(verify_classifier)

    apple_vocab = subcommands.add_parser(
        "check-apple-vocab", help="check vocab.txt's sha256 equals the Apple manifest's tokenizer_hash"
    )
    apple_vocab.add_argument("--manifest", required=True, type=Path)
    apple_vocab.add_argument("--vocab", required=True, type=Path)

    pack = subcommands.add_parser("pack-two-asset", help="pack a two-asset Core AI export beside vocab.txt")
    pack.add_argument("--export", required=True, type=Path, help="export prefix: <prefix>-embed.aimodel and <prefix>-encode.aimodel, "
                      "else <prefix>-embed/model.aimodel and <prefix>-encode/model.aimodel")
    pack.add_argument("--artifact-name", required=True)
    pack.add_argument("--vocab", required=True, type=Path)
    pack.add_argument("--output-dir", required=True, type=Path)
    pack.add_argument("--manifest", type=Path, help="apple manifest whose vocab and model entries are replaced")
    pack.add_argument("--export-record", type=Path, help="the pair's export measurement; it must meet the cross-encoder bar")
    pack.add_argument("--force", action="store_true",
                      help="replace the pair and vocab.txt targets in the output dir, never a one-asset <A>.aimodel")

    pack_onnx = subcommands.add_parser(
        "pack-onnx", help="pack vocab.txt and one onnx_dir into a deterministic gzip'd tar"
    )
    pack_onnx.add_argument("--root", required=True, type=Path, help="holds exactly vocab.txt and the artifact dir")
    pack_onnx.add_argument("--artifact", required=True, help="the onnx_dir name under --root")
    pack_onnx.add_argument("--tarball", required=True, type=Path, help="the tarball to write; must not exist")

    release_asset = subcommands.add_parser(
        "release-asset-id", help="print the id of a GitHub release's asset, given the release JSON"
    )
    release_asset.add_argument("--release", required=True, type=Path, help="a releases/tags/<tag> API answer")
    release_asset.add_argument("--name", required=True, help="the asset name, matched exactly")

    add_package_subcommands(subcommands)

    args = parser.parse_args(argv)
    try:
        if hasattr(args, "run"):
            return args.run(args)

        if args.command == "release-asset-id":
            try:
                release = json.loads(args.release.read_text())
            except (OSError, json.JSONDecodeError) as error:
                raise ManifestError(f"cannot read release {args.release}: {error}") from error
            print(release_asset_id(release, args.name))
            return 0

        if args.command == "pack-two-asset":
            return pack_two_asset_cli(args)

        if args.command == "check-apple-vocab":
            print(f"apple vocab matches tokenizer_hash {check_apple_vocab(args.manifest, args.vocab)}: {args.vocab}")
            return 0

        if args.command == "verify-cross":
            verify_manifest_files(
                args.manifest, args.root, args.platform, expected_identity=cross_identity(args)
            )
            print(f"verified {args.platform} cross-encoder manifest: {args.manifest}")
            return 0

        if args.command == "verify-classifier":
            verify_classifier_files(
                args.manifest, args.root, args.platform, expected_identity=classifier_identity(args)
            )
            print(f"verified {args.platform} classifier manifest: {args.manifest}")
            return 0

        if args.command == "verify":
            verify_manifest_files(
                args.manifest,
                args.root,
                args.platform,
                expected_identity=_identity_from_args(args),
            )
            print(f"verified {args.platform} manifest: {args.manifest}")
            return 0

        digest = pack_onnx_tarball(args.root, args.artifact, args.tarball)
        print(f"packed {args.tarball} sha256 {digest}")
        return 0
    # ExportBarError is a ManifestError, so it is caught first to keep its own exit code.
    except ExportBarError as error:
        print(f"export bar error: {error}", file=sys.stderr)
        return 3
    except ManifestError as error:
        print(f"manifest error: {error}", file=sys.stderr)
        return 1
