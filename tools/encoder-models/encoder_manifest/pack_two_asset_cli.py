from __future__ import annotations

import argparse

from .load_export_record import load_export_record
from .load_manifest import load_manifest
from .pack_two_asset import pack_two_asset
from .plan_two_asset import plan_two_asset
from .record_two_asset import record_two_asset
from .two_asset_manifest import two_asset_manifest
from .verify_manifest_files import verify_manifest_files


def pack_two_asset_cli(args: argparse.Namespace) -> int:
    """Run the pack-two-asset subcommand: pack, then record and verify when --manifest is given.

    With --manifest, the manifest is loaded, the pack is planned and the
    would-be manifest built from the planned entries before anything is
    written, so an unreadable manifest, a failing pack check, a vocabulary
    that is not the model's tokenizer or a manifest that would fail apple
    coverage writes nothing. Then the pair is packed, recorded from the
    packed copies' entries, and the manifest verified against output_dir.
    Errors propagate as ExportBarError or ManifestError for _main to map to
    its exit codes.
    """
    if args.manifest is not None:
        manifest = load_manifest(args.manifest)
        planned = plan_two_asset(args.export, args.artifact_name, args.vocab, args.output_dir,
                                 args.export_record, force=args.force)
        two_asset_manifest(manifest, planned, load_export_record(args.export_record))
    entries = pack_two_asset(args.export, args.artifact_name, args.vocab, args.output_dir,
                             args.export_record, force=args.force)
    if args.manifest is None:
        print(f"packed two-asset {args.artifact_name} into {args.output_dir}")
        return 0
    record_two_asset(args.manifest, entries, args.export_record)
    verify_manifest_files(args.manifest, args.output_dir, "apple")
    print(f"packed two-asset {args.artifact_name} into {args.output_dir}, recorded and verified {args.manifest}")
    return 0
