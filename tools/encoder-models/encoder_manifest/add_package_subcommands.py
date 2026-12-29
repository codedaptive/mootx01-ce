from __future__ import annotations

import argparse
from pathlib import Path

from .check_private_paths_cli import check_private_paths_cli
from .cli_arguments import _add_classifier_record_fields
from .pack_file_tarball import pack_file_tarball
from .verify_package_files import verify_package_files


def _verify_package(args: argparse.Namespace) -> int:
    identity = {"kind": args.kind, "model_id": args.model_id, "model_version": args.revision}
    verify_package_files(args.manifest, args.root, expected_identity=identity)
    print(f"verified {args.platform} package manifest: {args.manifest}")
    return 0


def _pack_files(args: argparse.Namespace) -> int:
    digest = pack_file_tarball(args.files, args.tarball, args.top)
    print(f"packed {args.tarball} sha256 {digest}")
    return 0


def add_package_subcommands(subcommands: argparse._SubParsersAction) -> None:
    private_paths = subcommands.add_parser(
        "check-private-paths", help="refuse a release tarball or directory whose files name a private location"
    )
    private_paths.add_argument("paths", nargs="+", type=Path, metavar="PATH")
    private_paths.set_defaults(run=lambda args: check_private_paths_cli(args.paths))

    verify_package = subcommands.add_parser(
        "verify-package", help="verify a package manifest's exact top-level entries, identity and digests"
    )
    verify_package.add_argument("--manifest", required=True, type=Path)
    verify_package.add_argument("--root", required=True, type=Path)
    verify_package.add_argument("--platform", required=True, choices=("apple", "onnx"))
    verify_package.add_argument("--kind", required=True)
    _add_classifier_record_fields(verify_package)
    verify_package.set_defaults(run=_verify_package)

    pack_files = subcommands.add_parser(
        "pack-files", help="pack the named plain files into a deterministic gzip'd tar"
    )
    pack_files.add_argument("--tarball", required=True, type=Path, help="the tarball to write; must not exist")
    pack_files.add_argument("--top", help="one folder name every file is packed under; none packs them flat")
    pack_files.add_argument("files", nargs="+", type=Path, metavar="FILE")
    pack_files.set_defaults(run=_pack_files)
