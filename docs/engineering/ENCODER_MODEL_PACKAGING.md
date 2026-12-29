---
title: Encoder Model Packaging
version: 1.0.8
status: working-internal
date: 2026-12-23
description: "How the pinned Arctic encoder and retained MiniLM floor become verified external artifacts and packaging inputs. 0.3.0: (hand-staging instructions removed; release asset layout and fetch script described; shipped layouts documented for all four distribution paths. 0.4.0: ADR-028 E4) the Core AI `.aimodel` (dynamic batch and sequence, CLS pooled, float32) ships beside the CoreML asset for macOS 27 / iOS 27; manifest type `aimodel_dir`; export recipe `export-coreai.py`. 0.5.0: ADR-029, Core AI is the one Apple runtime; the CoreML converter and `.mlmodelc` assets are retired; the cross encoder ships as an `.aimodel` too; floor macOS 27 / iOS 27. 0.7.0: the Neural Engine export form (fp16, Int16/Float16 inputs, finite -1e4 mask, fifteen fixed entrypoints) and the export-time accuracy bar. 0.8.0: six product shapes read from the asset by the seams. 0.9.0: the required-model list and the installers' verification. 0.10.0: the one installed-share resolver and the runtime resolution order. 0.10.1: the app-resource exception stated. 0.11.0: a release tag missing from the build's repository fails naming the tag and the repository; no fallback to another repository."
---

# Encoder Model Packaging

The paths below identify the prepared packaging inputs. The Xcode and installer
entries remain proposals for the packaging lane to apply and qualify.

## Model records

The active WP-H model is `arctic-embed-s-w60`:

- HF source: `Snowflake/snowflake-arctic-embed-s`
- pinned revision and `model_version`:
  `e596f507467533e48a2e17c007f0e1dacc837b33`
- dimension 384, CLS pooling
- query prefix exactly
  `Represent this sentence for searching relevant passages: `; empty document
  prefix
- 60-word windows, overlap divisor 2, maximum 32 spans, maximum sequence 512
- tokenizer hash
  `07eced375cec144d27c900241f3e339478dec958f92fddbc551f295c992038a3`

`minilm-l6-v2-w60` is the audition floor, and in the Rust port a required
package: CorpusKit's ONNX all-MiniLM-L6-v2 span encoder (ADR 0085). Its profile
keeps mean pooling, no prefixes, and maximum sequence 256. The root platform
manifests describe the active Arctic model; `encoder-models-minilm-apple.json`
keeps the floor's Apple record, and `encoder-models-minilm-onnx.json` is the
manifest of the ONNX package the Rust port installs.

## Pipeline and external workspace

The repository destination for the pipeline is `tools/encoder-models/`. The
current controlled staging paths are (`ENCODER_WORK` is the encoder work root on a local volume, outside the repository; `<run>` is the build run label):

```text
pipeline: $ENCODER_WORK/arctic-embed-s-w60/work/<run>/pipeline
venv:     $ENCODER_WORK/arctic-embed-s-w60/work/<run>/venv
evidence: $ENCODER_WORK/arctic-embed-s-w60/work/<run>/evidence
output:   $ENCODER_WORK/arctic-embed-s-w60
apple:    $ENCODER_WORK/arctic-embed-s-w60/apple
```

Large binaries stay in this external workspace. They are never committed.

The pipeline contains:

| File | Purpose |
|---|---|
| `build-all.sh` | Resolve one profile and build its Apple artifact outside Git; the arctic profile lays out the aimodel two-asset export (`--two-asset-export`, `--two-asset-record`); the minilm profile also imports, verifies and packs its ONNX package (`--onnx-source`, `--onnx-only`) |
| `export-coreai.py` | Export the Core AI asset the Swift port runs |
| `export-onnx.py` | Export the fp16 ONNX graphs the Rust port runs (`--kind encoder`, `cross-encoder` or `token-classifier`) |
| `import-onnx-source.py` | Import the pinned lab ONNX artifact as the MiniLM package: check its graph and weights, rewrite only the graph's external-data locations, check the result's sha256 |
| `manifest_tools.py` | Create manifests and verify exact coverage, identity, and digests; `release-asset-id --release FILE --name NAME` prints the id of the release asset named exactly NAME in a release JSON, and fails when there is none (`fetch-release.sh`'s `GH_TOKEN` path) |
| `test_manifest_tools.py` | Offline fail-closed manifest and directory-hash tests |
| `encoder-models-arctic-v2-apple.json` | Active Arctic Apple manifest: the Neural Engine embed/encode pair (the arctic profile's default) |
| `encoder-models-arctic-v2-onnx.json` | Active Arctic ONNX manifest (the Rust port on every platform): the imported lab graph |
| `encoder-models-apple.json`, `encoder-models-onnx.json` | The earlier single-asset Arctic Apple manifest and six-shape Arctic ONNX manifest; the required list (`required_models.py`) names the v2 pair instead |
| `encoder-models-minilm-apple.json` | The MiniLM floor's Apple record |
| `encoder-models-minilm-onnx.json` | The MiniLM ONNX manifest (the Rust port's required span package) |
| `vocab/vocab.txt` | Vendored WordPiece vocabulary shared by both current profiles |

## Prerequisites and frozen runtime

The successful Arctic conversion used Python 3.11.16, coremltools 9.0, torch
2.7.0, transformers 4.51.3, tokenizers 0.21.4, numpy 1.26.4, and safetensors
0.8.0. It used Xcode 27.0 build 27A5218g and `coremlcompiler` SHA-256
`946fca15b0ea36e51d675a50fc1d846fa338d8241cd3944e3d3e203762e40d81`.
The complete Python freeze lives in the external evidence directory.

## Build from the pinned local snapshot

```bash
PYTHON_BIN=$ENCODER_WORK/arctic-embed-s-w60/work/<run>/venv/bin/python \
COREAI_PYTHON=<the Core AI PyTorch environment's python> \
tools/encoder-models/build-all.sh \
  --profile arctic \
  --output-root $ENCODER_WORK/arctic-embed-s-w60 \
  --two-asset-export <lab export dir>/SW-VEA-two-asset-fp16 \
  --two-asset-record <the pair's accuracy record>.export.json \
  --force
```

The arctic profile ships the Neural Engine two-asset form (below) and runs no
Core AI export. Without `--two-asset-export PREFIX` and `--two-asset-record
FILE` it exits 2 before it writes anything. The pack checks each half's
function names and tensor signatures through Core AI, and the record against
the bar; a missing record, or one that misses the bar or is not for these
halves, exits 3 and lays out nothing. A profile that runs the Core AI export
(minilm, minilm-cross) builds from a local snapshot, the release path, which
performs no model download: omitting `--source-dir` is rejected unless the
caller explicitly supplies `--allow-network`. `--output-root` is always required, and the scripts reject a
binary output inside a Git checkout or the pipeline source directory.

No profile keeps a Linux flat manifest. The minilm profile builds its Rust
package from the pinned lab ONNX artifact: `--onnx-source <dir>` names the
artifact directory, and `ONNX_PYTHON` names a python that has the `onnx`
package. `import-onnx-source.py` checks the source graph and weights against
the manifest's `ext.onnx_source` digests, copies the weights byte for byte under
the shipped name, rewrites only the graph's external-data locations, and checks
the rewritten graph against `ext.onnx_export.graph_sha256`, all before it writes
anything. The build then verifies the package against its manifest and packs
`<output-root>/minilm-l6-v2-w60-onnx.tar.gz` (`manifest_tools.py pack-onnx`).
`--onnx-only` skips the Apple artifact. The other profiles refuse
`--onnx-source` and `--onnx-only`: their Rust package is the ONNX export below
(ADR 0030, ADR 0085).

## Apple artifact

The arctic profile lays out:

```text
apple/ArcticEmbedS-embed.aimodel/   the embedding half (the Neural Engine two-asset form, ADR 0026)
apple/ArcticEmbedS-encode.aimodel/  the encoder half
apple/vocab.txt
```

A profile that runs the Core AI export writes `apple/<Artifact>.aimodel/`
(ADR-028 E4, ADR-029), its export record `apple/<Artifact>.export.json`
(digests, shapes, fixture vectors) and `apple/vocab.txt`.

The Core AI export (`tools/encoder-models/export-coreai.py`, run from the
Core AI PyTorch environment named by `COREAI_PYTHON`) produces the asset in
the form the Neural Engine runs: fp16 weights and activations; `input_ids`
as Int16 `[B, L]` (the cross encoder adds Int16 `token_type_ids`); a Float16
`attention_mask` `[B, L]` (1 real, 0 pad) applied inside the exported graph
as a finite `-1e4` added to the attention scores, so an all-pad row stays
finite; and one static entrypoint per shape, named `r<rows>_l<length>`, for
the six product shapes 1×32, 1×64, 16×128, 64×128, 16×256 and 1×512 (the
`SHAPES` table in `export-coreai.py`; six entrypoints sharing one copy of
the weights; no `main`). The seams read the shapes from the loaded asset's
entrypoint names, plan a batch so each chunk runs on the smallest shape that
holds it (shortest length, then fewest rows) and send inputs above 256
positions one at a time on 1×512; no shape size is written in the kit, so a
different export changes the shapes without a code change. Six shapes
compile in about 80 s on a binary's first Arctic load against 538 s for the
fifteen-shape export that preceded them. Sentence encoders return one fp16 output `pooled` `[B, 384]`,
pooled the way the profile declares (`--pooling cls|mean`; Arctic is CLS);
the cross encoder's export (`--kind cross-encoder`) returns fp16 `logits`
`[B]`. The export record carries, per entrypoint, the max abs difference
against the float32 HF model and the finiteness of every row, and the bar
(the encoder's minimum cosine against float32 at least 0.9997, the Neural
Engine's own fp16 arithmetic, the cross encoder's same top-1 pair); a missed
bar fails the export and leaves the
manifest alone. The apple manifest covers exactly `vocab.txt` and the one
`aimodel_dir` entry, with `ext.coreai_export` naming `dtype: float16` and the
six `shapes`. There is no CoreML artifact: the product floor is macOS 27 /
iOS 27, where Core AI is present (ADR-029).

**The Neural Engine two-asset form (ADR 0026).** Team aimodel may hand a model as
two assets, with the embedding lookup on the Neural Engine. The lab writes them
as `<name>-embed/model.aimodel` (functions `embed_r<R>_l<L>`, taking the Float16
pair `input_hi` = id / 256 and `input_lo` = id % 256) and
`<name>-encode/model.aimodel` (functions `encode_r<R>_l<L>`). Such a model is
installed flat, as `<Artifact>-embed.aimodel` and `<Artifact>-encode.aimodel`
beside `vocab.txt` in the one model directory; the packer maps the lab layout onto
these names. Its apple manifest covers exactly `vocab.txt` and the two
`aimodel_dir` entries. A manifest holds either the one `aimodel_dir` entry or the
pair, never both, and a model's single `<Artifact>.aimodel` is retired when its
pair ships. The cross encoder (`cross-encoder-models-apple.json`) was the first such
model; Arctic (`encoder-models-arctic-v2-apple.json`) ships the same way. A model directory that holds only one asset of the pair is not a
usable model: the directory resolver logs it and returns no directory before
it hashes `vocab.txt`, and loading the pair from such a directory throws
`modelUnavailable` (CORPUSKIT_SPEC § 12).

fp16 is the engine's native arithmetic; a float32 or Int32-input asset runs on
the GPU instead (Core AI places it there without an error). The earlier fp16
rejection came from the attention-mask sentinel: adding `finfo(fp16).min` to a
score overflows to `-inf` and an all-pad row became NaN. The export now adds a
finite `-1e4` and checks at export time that an all-pad row leaves every real
row finite (measured 2026-10-01).

The active Arctic Apple manifest records the two shipped directories'
digests (type `aimodel_dir`): `ArcticEmbedS-embed.aimodel`
`85553b9aefd99be043db336ba2941b389ee4a2387e6d7fbca2fa6033f42f099b` and
`ArcticEmbedS-encode.aimodel`
`238f5c54fcfa1c0b5102a19c4ab3e225669fb7f80969fb99a1fbf203b9158f39`. Directory hashes use sorted POSIX relative paths,
framed path lengths, framed file sizes, and file bytes; symlinks are rejected.

## Rust artifact (ONNX, every platform)

The Rust port runs every model on ONNX Runtime (ADR 0030). For the cross
encoder, `export-onnx.py` writes the fp16 export, one graph per shape of the
six-shape ladder, into the artifact directory beside `vocab.txt`:

```text
MsMarcoMinilmL6CrossV1/   the fp16 graphs and their shared weights file
vocab.txt
```

Its ONNX manifest (`cross-encoder-models-onnx.json`) covers exactly
`vocab.txt` and the one `onnx_dir` entry, with `ext.onnx_export` naming `dtype: float16`, the six
`shapes` and the input types.

The MiniLM span encoder's package is the imported lab graph (ADR 0085), laid
out the same way under `MiniLM-L6-v2/`: one graph, `MiniLM-L6-v2-r1_l256.onnx`,
over the weights file `MiniLM-L6-v2.weights`, beside `vocab.txt`. Its one shape
is `r1_l256`. It takes the token ids as three float16 planes (`input_high`,
`input_mid`, `input_low`) with a float16 `attention_mask`, and returns the
mean-pooled `pooled` output. Its manifest (`encoder-models-minilm-onnx.json`)
covers exactly `vocab.txt` and the one `onnx_dir` entry, with `ext.onnx_source`
pinning the lab artifact and `ext.onnx_export` naming the dtype, the shape, the
inputs, the output, the weights file and the graph's sha256.

Arctic's Rust package is an imported lab graph too
(`encoder-models-arctic-v2-onnx.json`, `ext.onnx_source` naming the lab
artifact `VEA-arctic-s-onnx-fp16-hilo-r5`), under `ArcticEmbedS/`: one graph,
`ArcticEmbedS-r1_l512.onnx`, over `ArcticEmbedS.weights`, beside `vocab.txt`.
Its one shape is `r1_l512`; it takes the same three float16 id planes and
float16 `attention_mask`, and returns the CLS-pooled `pooled` output.
`build-all.sh`'s arctic profile does not build it (`--onnx-source` is the
minilm profile's).

## Release asset

The encoder model ships as versioned release assets on the
`codedaptive/mootx01-ee` repository, tag `models-arctic-embed-s-w60-v2` for both
the Apple and the ONNX asset; `distribution/required-models.tsv` names each row's
tag, asset and sha256, and is the one place they are pinned.

Each edition fetches its required models from its own repository (an Enterprise
build `codedaptive/mootx01-ee`, a Community build `codedaptive/mootx01-ce`, or
the one `MOOTX01_REPO` names), so each repository must carry the `models-*`
tags. A tag missing from that repository is a failure that names the tag, the
asset and the repository: `mootx01 install` / `upgrade`, `install.sh`,
`install.ps1` and `fetch-release.sh` never try a second repository
(the outcome is in INSTALLER_INTERFACE, "A missing
release").

| Asset | Platform |
|---|---|
| the `apple` row's asset | macOS 27 / iOS 27 (Core AI `.aimodel` + `vocab.txt`, ADR-029) |
| the `linux` row's asset | the Rust port on every platform (ONNX `ArcticEmbedS/` + `vocab.txt`) |

Both assets are verified by `manifest_tools.py verify` against their platform
manifests (HF repo `Snowflake/snowflake-arctic-embed-s`, revision
`e596f507467533e48a2e17c007f0e1dacc837b33`).

The MiniLM span encoder ships for the Rust port only, tag
`models-minilm-l6-v2-w60` (HF repo `sentence-transformers/all-MiniLM-L6-v2`,
revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`), verified by
`manifest_tools.py verify` against `encoder-models-minilm-onnx.json`:

| Asset | Platform | sha256 |
|---|---|---|
| `minilm-l6-v2-w60-onnx.tar.gz` | the Rust port on every platform (ONNX `MiniLM-L6-v2/` + `vocab.txt`) | `98e4729e4904afa51aefec5c03e026a7414277b570fcb161189ed02eac037673` |

The cross encoder ships the same way, tag `models-ms-marco-minilm-l6-cross-v1`
(HF repo `cross-encoder/ms-marco-MiniLM-L-6-v2`, revision
`233902d25c440f23af6f7d6e94d2946bac0bee0a`), verified by
`manifest_tools.py verify-cross`:

| Asset | Platform | sha256 |
|---|---|---|
| `ms-marco-minilm-l6-cross-v1-apple-ff44b2ae.tar.gz` | macOS 27 / iOS 27 (Core AI six-shape `.aimodel` + `vocab.txt`; checksums in `ms-marco-minilm-l6-cross-v1-apple-ff44b2ae.SHA256SUMS`) | `0bd19b286ef2d8108d0e518c3e09307d9f307cf90c008dc35aa415bb65d7dc00` |
| `ms-marco-minilm-l6-cross-v1-apple-b62a5277.tar.gz` | macOS 27 / iOS 27 (Core AI six-shape fp16 two-asset pair `MsMarcoMinilmL6CrossV1-embed.aimodel` + `-encode.aimodel` + `vocab.txt`; checksums in `ms-marco-minilm-l6-cross-v1-apple-b62a5277.SHA256SUMS`) | `cef910462c31f4ce660e6b02fd5b51827875bdc45ae33958713f8f08099a4213` |
| `ms-marco-minilm-l6-cross-v1-onnx.tar.gz` | the Rust port on every platform (ONNX `MsMarcoMinilmL6CrossV1/` + `vocab.txt`) | `92ccd86c7b16e3f833a772840c3d9209d4e2fbefef5b8e15a0f9a5b2a87bf7ab` |

The earlier Apple asset, `ms-marco-minilm-l6-cross-v1-apple.tar.gz` (`a4dfbc3a…`, the pre-six-shape layout), stays on the release unchanged, with the release's `SHA256SUMS`. A published asset is never replaced in place (R-300). EE fetches the b62a5277 pair asset above; the ff44b2ae and original apple assets stay on the release unchanged for the builds that pin them (R-300).

## Fetch script

`tools/encoder-models/fetch-release.sh` downloads, sha256-verifies, and
manifest-verifies a model for a given platform: `apple` for the Swift port,
`onnx` for the Rust port on every platform. The model is `arctic-embed-s-w60` by
default, or `minilm-l6-v2-w60` (`onnx` only: it has no Apple package),
`ms-marco-minilm-l6-cross-v1` or `gliclass-instruct-edge-v1`. The
pins come from `distribution/required-models.tsv`, whose `linux` rows are the
ONNX assets:

```bash
tools/encoder-models/fetch-release.sh apple <dest-dir> [model-id]
tools/encoder-models/fetch-release.sh onnx  <dest-dir> [model-id]
tools/encoder-models/fetch-release.sh --required <apple|linux> <models-dir>
```

The script is idempotent: an already-verified dest-dir is left intact. Force
re-download with `FETCH_NOCACHE=1`. It downloads with `gh` when `gh` is on
PATH, and otherwise with curl, or wget when curl is absent. With `GH_TOKEN` set,
curl or wget go through the GitHub REST API, which reaches a private repository's
assets:
- the release JSON from `releases/tags/<tag>`;
- the asset's id from `manifest_tools.py release-asset-id`;
- `releases/assets/<id>`, without following its redirect;
- the signed storage URL it redirects to, fetched with no token.

The token is read from 0600 files, never from the argument list. Without
`GH_TOKEN`, they fetch the asset's browser download URL. A failed download exits
1 naming the tag, the asset and the repository; it asks no other repository
(INSTALLER_INTERFACE, Install routine and required models).

## Shipped layouts

### macOS/iOS app bundle

The release CI places the Apple model at
`share/mootx01/models/arctic-embed-s-w60/` in the build workspace, then the
Xcode build (via `project.yml` `Resources/arctic-embed-s-w60` folder resource)
bundles it into the `.app`. At runtime, `ModelDirectoryResolver` slot 2 (bundle
resources) finds it by model ID.

```text
Mootx01.app/Contents/Resources/arctic-embed-s-w60/ArcticEmbedS-embed.aimodel/
Mootx01.app/Contents/Resources/arctic-embed-s-w60/ArcticEmbedS-encode.aimodel/
Mootx01.app/Contents/Resources/arctic-embed-s-w60/vocab.txt
```

### macOS/Linux release tarball

The release tarball ships model files at the share path beside the binary:

```text
mootx01
moot-mgr
share/mootx01/models/arctic-embed-s-w60/ArcticEmbedS-embed.aimodel/    (Apple)
share/mootx01/models/arctic-embed-s-w60/ArcticEmbedS-encode.aimodel/   (Apple)
share/mootx01/models/arctic-embed-s-w60/vocab.txt

share/mootx01/models/arctic-embed-s-w60/ArcticEmbedS/            (Linux: ONNX)
share/mootx01/models/arctic-embed-s-w60/vocab.txt
share/mootx01/models/minilm-l6-v2-w60/MiniLM-L6-v2/
share/mootx01/models/minilm-l6-v2-w60/vocab.txt
share/mootx01/models/ms-marco-minilm-l6-cross-v1/MsMarcoMinilmL6CrossV1/
share/mootx01/models/ms-marco-minilm-l6-cross-v1/vocab.txt
```

`install.sh` extracts the tarball and copies the `share/` tree one
level above the binary install directory so the resolver's share slot resolves:

```text
<install_prefix>/bin/mootx01
<install_prefix>/share/mootx01/models/arctic-embed-s-w60/<files>
```

### Required models and the installers

The packages every install carries (today, the Arctic span encoder in both
ports, and in the Rust port also the MiniLM span encoder and the cross encoder)
are named once, in `distribution/required-models.tsv`, with each release
asset's sha256 and every file's (or `.aimodel` directory's) pin. The release
build fetches them with `fetch-release.sh --required <platform>
share/mootx01/models`, which, once every package verifies, also places
`distribution/THIRD_PARTY_MODEL_NOTICES.txt` at
`share/mootx01/models/THIRD_PARTY_MODEL_NOTICES.txt`; `mootx01 install` and `mootx01 upgrade` verify and place
them in the share slot through the install routine; the installer scripts
verify them as well. The contract is INSTALLER_INTERFACE § Install routine and
required models.

### Windows installer (Inno Setup)

`distribution/windows/mootx01-setup.iss` installs the release zip's whole
`{#BinDir}\share\` tree to `{app}\..\share` (where
`{app}` is `MOOTX01_INSTALL_DIR` when it is set and not empty, else `{%USERPROFILE}\.mootx01\bin`), matching the
share-slot layout.

### Windows zip (install.ps1)

`install.ps1` copies the zip's whole `share\` tree to
`<install_dir>\..\share\`, then verify every required package against the
pins in its generated block (the list's rows, `required_models.py ps1`) and
fetch one that is missing or does not verify, its asset sha256 checked.

## Untracked packaging inputs (app bundle path)

The `apps/Mootx01-App/Resources/arctic-embed-s-w60/` directory is a
packaging input placed by the release CI before the Xcode build. It is
excluded from Git (`.gitignore`). The release CI fetches it via
`fetch-release.sh apple`. Only source, manifests, tests, and documentation
enter version control; the large binary model files do not.

## Runtime integrity and registry handoff

The platform manifests record every packaged file digest. Runtime resolution
uses `sha256(vocab.txt)` as the fast sentinel and treats a mismatch as model
unavailable. Large model artifacts are verified by this build pipeline and
sealed by the later packaging step.

The active seed row and resolver tables must match the Arctic manifests exactly.
Those are product changes owned outside this pipeline. A different
`model_version`, tokenizer hash, pooling policy, prefix, dimension, sequence
limit, or window geometry requires coordinated registry and re-index handling.

### Runtime resolution order

The span and cross encoders and the NuExtract fact extractor resolve, from every
surface that runs them (the CLI, `serve`, the daemon provider bundle), through
one resolver per port,
Swift `MootProductIdentity.InstalledShare`, Rust
`moot_product_identity::installed_share` (contract: INSTALLER_INTERFACE § The
installed share). In order:

1. explicit file settings, where the model has them (the fact extractor's
   `fact_extraction` asset and tokenizer keys);
2. the configured directory, `<configuration dir>/models/<model_id>/`;
3. the Swift app targets only: the bundle resource `<model_id>/` (the
   Mootx01-App path above);
4. the installed share, `<install dir>/../share/mootx01/models/<model_id>/`.

The install directory is the executable's own directory after links are
resolved, except that an executable at `<X>.app/Contents/MacOS/<exe>` belongs to
the directory holding `<X>.app`: the daemon provider at
`~/.mootx01/bin/Mootx01DaemonProvider.app` reads `~/.mootx01/share`, where the
installers and the install routine put the models. Nothing inside an app bundle
is a share candidate. The one in-bundle location read is step 3, the bundle's
resource folder, which only the Mootx01-App targets fill; the daemon provider
ships no model resource, so for it, with no configured or installed copy, the
model is missing.
