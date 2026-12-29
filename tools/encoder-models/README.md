# Encoder model artifact pipeline

This directory builds pinned encoder artifacts and verifies their manifests.
Model binaries and build environments must stay outside Git.

## Profiles

| Profile | Registry role | HF revision | Pooling | Prefix | Maximum sequence |
|---|---|---|---|---|---:|
| `arctic` | seed | `Snowflake/snowflake-arctic-embed-s@e596f507467533e48a2e17c007f0e1dacc837b33` | CLS | queries only: `Represent this sentence for searching relevant passages: ` | 512 |
| `minilm` | retained audition floor | `sentence-transformers/all-MiniLM-L6-v2@1110a243fdf4706b3f48f1d95db1a4f5529b4d41` | attention-masked mean | none | 256 |
| `minilm-cross` | retrieval-time cross encoder | `cross-encoder/ms-marco-MiniLM-L-6-v2@233902d25c440f23af6f7d6e94d2946bac0bee0a` | classifier head (pooler tanh, one logit) | none | 512 (pair) |

`encoder-models-arctic-v2-apple.json` describes Arctic's shipped Apple pair
(`ArcticEmbedS-embed.aimodel`, `ArcticEmbedS-encode.aimodel`);
`encoder-models-apple.json` is the earlier single-asset record, still read by
CorpusKit's seed tests.
`encoder-models-minilm-apple.json` is the original historical floor record and
should remain byte-for-byte unchanged. `encoder-models-minilm-onnx.json`
describes the MiniLM ONNX package.
`cross-encoder-models-apple.json` describes the cross encoder; its record
carries the `CrossEncoderProfile` fields (`max_sequence`, `pool`, `head`,
`spans`, `rrf_k`) under `kind: cross_encoder` instead of the encoder geometry,
and `manifest_tools.py verify-cross` is its verifier.

`arctic` is the default profile. It builds the Apple pair only, recorded in
`encoder-models-arctic-v2-apple.json`, and needs `--two-asset-export PREFIX
--two-asset-record FILE`: without `--two-asset-export`, `build-all.sh` exits 2
before it writes anything, and without the record the pack exits 3.

## External paths

Run these setup commands from anywhere inside the repository. Adjust the
external paths when using another controlled workspace.

```bash
ENCODER_REPO_ROOT="$(git rev-parse --show-toplevel)"
ENCODER_WORK_ROOT=/Volumes/llm_models/benchmark/work/encoder-models/arctic-embed-s-w60/work/wp-h-codex-20260905
ENCODER_OUTPUT_ROOT=/Volumes/llm_models/benchmark/work/encoder-models/arctic-embed-s-w60
ENCODER_EVIDENCE_ROOT="$ENCODER_WORK_ROOT/evidence"
ENCODER_PYTHON="$ENCODER_WORK_ROOT/venv/bin/python"
ARCTIC_SOURCE="$HOME/.cache/huggingface/hub/models--Snowflake--snowflake-arctic-embed-s/snapshots/e596f507467533e48a2e17c007f0e1dacc837b33"
```

The Apple export (`export-coreai.py`) runs under the Core AI PyTorch
environment named by `COREAI_PYTHON`: it imports `coreai_torch`,
`coreai.runtime`, `torch`, `transformers` and `numpy`. Its export record
(`<artifact>.export.json`) records the `coreai_torch`, `coreai-core`,
`torch` and `transformers` versions of the run that produced the asset.

## Build Arctic from its two-asset export

```bash
COREAI_PYTHON=/path/to/coreai-torch/.venv/bin/python \
PYTHON_BIN="$ENCODER_PYTHON" \
bash "$ENCODER_REPO_ROOT/tools/encoder-models/build-all.sh" \
  --profile arctic \
  --output-root "$ENCODER_OUTPUT_ROOT" \
  --source-dir "$ARCTIC_SOURCE" \
  --two-asset-export <prefix> \
  --two-asset-record <record.json> \
  --force
```

This creates `apple/` under the external output root: `vocab.txt`,
`ArcticEmbedS-embed.aimodel` and `ArcticEmbedS-encode.aimodel`, packed from the
halves under `<prefix>` and checked against `<record.json>` (see the next
section). `--force` replaces only those three exact Apple outputs. The arctic
profile runs no Core AI export, so the pack does not read `--source-dir`;
`build-all.sh` still requires `--source-dir` or `--allow-network`.
`build-all.sh` checks that the sha256 of the vocab.txt it passes to the pack
equals the Apple manifest's `tokenizer_hash`
(`manifest_tools.py check-apple-vocab`), and stops on a mismatch.

`--allow-network` and `--source-dir` are mutually exclusive, and one of them is
required unless `--onnx-only` is given. The Core AI export needs a verified
local snapshot, so the `minilm` and `minilm-cross` profiles take
`--source-dir` whenever they run it; the `arctic` profile never runs it. `--allow-network` without `--source-dir`
builds only with `--two-asset-export`, which packs an export already on disk.
The `minilm` profile's ONNX package is never downloaded: it is imported from
`--onnx-source`.

## The Apple asset is Core AI (ADR-028 E4, ADR-029)

Every Apple profile ships either one asset, `<artifact>.aimodel` (export-coreai.py), or a two-asset pair, `<artifact>-embed.aimodel` and `<artifact>-encode.aimodel`. `build-all.sh --two-asset-export PREFIX --two-asset-record FILE` lays the pair out through `manifest_tools.py pack-two-asset`, run under the Core AI Python (`COREAI_PYTHON`). It takes each half from `PREFIX-embed.aimodel` or `PREFIX-embed/model.aimodel`, and the same for encode.

`export-coreai.py` exports the one asset from the pinned snapshot through
coreai-torch, in the form the Neural Engine runs: fp16 weights and activations, Int16 `input_ids` (and
`token_type_ids`), a Float16 `attention_mask`, the pad positions masked with a
finite `-1e4` so an all-pad row stays finite, and one static entrypoint per
product shape, `r<rows>_l<length>` for the six shapes of `SHAPE_LADDER`
(`encoder_manifest/constants.py`; the script's `SHAPES` reads them from it) (1×32, 1×64, 16×128, 64×128, 16×256, 1×512; sharing one copy of the
weights; no `main`). The seams read the shapes back from the asset's
entrypoint names.
Sentence encoders return `pooled` `[B, 384]` fp16 (CLS for arctic; mean for minilm, per the profile's pooling); the cross encoder
(`--kind cross-encoder`) returns `logits` `[B]` fp16. `build-all.sh` runs the export for the Apple side unless it is given `--two-asset-export` (always the case for `arctic`), and needs the Core
AI PyTorch environment named by `COREAI_PYTHON` (coreai-torch with its
runtime); there is no CoreML converter any more.

```bash
COREAI_PYTHON=/path/to/coreai-torch/.venv/bin/python \
PYTHON_BIN="$ENCODER_PYTHON" \
bash "$ENCODER_REPO_ROOT/tools/encoder-models/build-all.sh" \
  --profile arctic \
  --output-root "$ENCODER_OUTPUT_ROOT" \
  --source-dir "$ARCTIC_SOURCE" \
  --two-asset-export <prefix> \
  --two-asset-record <record.json> \
  --force
```

The export writes `<artifact>.aimodel`, `<artifact>.export.json` (source
digests, the entrypoints, the fixture's float32 reference vectors or logits,
and per entrypoint the saved asset's max abs difference against the float32
HF model, whether every row including the all-pad rows stayed finite, and the
bar: the encoder's minimum cosine at least 0.9997, the cross encoder's same
top-1 pair) and `vocab.txt` under `apple/`. A missed bar fails the export
(exit 3) and leaves the manifest alone; otherwise the asset is recorded as
the apple manifest's `aimodel_dir` entry, with `ext.coreai_export`
naming `dtype: float16` and the six `shapes`. A pair is packed only when all of these hold, and every check runs before anything is written: its export record (export-coreai's `.export.json` shape) holds kind cross-encoder, dtype float16, and exactly one check row for each of the six shapes, each recorded `passed`, with top-level `passed` true; its `asset_sha256` embed and encode digests are the pair's directory digests; Core AI reads exactly `embed_<shape>` functions in the embed asset and `encode_<shape>` in the encode asset, for the six shapes, each with the tensor signature CROSSENCODER_SPEC 5.11 gives (embed: float16 `input_hi`, `input_lo`, `token_type_ids` `[B, L]` in, `embeddings` `[B, 384, 1, L]` out; encode: `embeddings` and `attention_mask` in, `logits` `[B]` out). No pack target (`vocab.txt`, the two asset folders) may be, hold or sit inside a source (the halves, `vocab.txt` or the record), compared by file identity (device and inode, symlinks followed) and by resolved path, even with `--force`. A missing or failing record exits 3; a wrong function set or signature, an overlapping target, a tokenizer mismatch or a coverage failure exits 1. A packed pair is recorded as two `aimodel_dir` entries beside `vocab.txt`, with `ext.coreai_export` taken from the record.

## The Rust asset is ONNX Runtime (RUST_ONNX_ENCODER_SPEC)

The Rust build runs the same two encoders through ONNX Runtime on every
platform (on Apple hardware its Core ML provider runs them on the Neural
Engine). `export-onnx.py` exports the pinned snapshot in the same form as the
Core AI export: fp16, the pad masked inside the graph with a finite `-1e4`,
one fixed-shape graph per product shape, `<artifact>-r<rows>_l<length>.onnx`,
over one shared `<artifact>.weights` file; int32 `input_ids` (and
`token_type_ids`) because ONNX's lookup takes int32 or int64 indices, a
float16 `attention_mask`, `pooled` `[B, 384]` or `logits` `[B]` fp16 out. The
seams (`corpus-kit-providers` `onnx_span_inference.rs`, `onnx_pair_inference.rs`)
read the shapes from the graph file names and plan each chunk onto the
smallest shape that holds it, the same `ShapeLadder` rule as the Swift seams.

`export-onnx.py --kind token-classifier` is a user export tool for LLMLingua-2. It must produce exactly the
`token-classifier-hilo` form that ships: Float16 weights, one 1 x 512 graph, Float16 `input_high`, `input_mid` and
`input_low` (each id split by ModelRuntimeKit's token-id split, id = (high*64 + mid)*64 + low) plus a Float16
`attention_mask`, and an fp16 `keep_logit` out. The Core AI export (`export-llmlingua-coreai.py`) takes each id as
two Float16 digits, `input_hi` and `input_lo` (id = hi*256 + lo).

The onnx manifests (`encoder-models-onnx.json`, `encoder-models-minilm-onnx.json`,
`cross-encoder-models-onnx.json`) cover exactly `vocab.txt` and the one `onnx_dir` entry (the graph directory,
digested as a directory like `aimodel_dir`), with `ext.onnx_export` naming the
dtype, the shapes, the inputs and the output. `manifest_tools.py verify
--platform onnx` checks a staged directory against them;
`fetch-release.sh onnx <dest> <model-id>` pulls the published asset named by
the list's linux row; `fetch-release.sh --required linux` installs the three onnx
packages (the Arctic and MiniLM span encoders and the cross encoder), which is
what every Linux and Windows install carries.

`fetch-release.sh` downloads with `gh` only when
`gh auth token --hostname github.com` exits 0 and prints a token (gh's own
login, or `GH_TOKEN`, which gh reads); a `gh` on PATH that is not logged in is
skipped, and the download goes through curl or wget. With `GH_TOKEN` set, curl
or wget go through the GitHub REST API: the release JSON from
`releases/tags/<tag>`, the asset's id from
`manifest_tools.py release-asset-id`, then `releases/assets/<id>` without
following its redirect, and the signed storage URL it redirects to fetched with
no token; the token is read from 0600 files, never from the argument list.
A redirect on the `releases/tags/<tag>` request is not followed: the download
fails and names the tag, the asset and the repository.
Without `GH_TOKEN` they fetch the asset's browser download URL; a 401 or 404
there fails with `release tag <tag> (asset <asset>) unauthorized or missing in
<repo> (private repo? log in with gh or set GH_TOKEN); no other repository is
tried`. Any other failed download, and every failed download made through `gh`
or with `GH_TOKEN`, names the tag, the asset and the repository as not found.
`manifest_tools.py release-asset-id --release FILE --name NAME` reads a release
JSON and prints the id of the asset named exactly NAME; it fails when the
release has no asset of that name.

`make publish-encoder-assets LINES=<lines file> DIR=<tarball folder>` publishes
the extractor's base and adapter archives, as listed in the lines file's
`packages`, as release assets. The tag is `models-<family>` (the row id without
`-coreai` or `-onnx`) and the asset is the row's `archive`, and every row's
`expected_url` must equal
`https://github.com/<repo>/releases/download/<tag>/<asset>`. Before it changes
anything, it checks every tarball's size and sha256 against its row, refuses an
asset over 2 GiB (GitHub's cap), and reads every release the rows name. A missing
release is created as a prerelease (not latest, titled with its tag, targeting
`develop/1.1.x`), and a missing asset is uploaded. An existing asset is kept when
its size and `sha256:` digest match, and refused, by tag and name, when they
differ or when it has no digest: nothing is downloaded, deleted or replaced. A
refusal says which of size, digest or a missing digest caused it. Each `create`,
`upload` and `keep` line prints as its action completes, so after a failed upload
the earlier lines show what was already created or uploaded. `DRY_RUN=1` prints
the `create`, `upload` and `keep` lines, each prefixed `dry-run: `, and changes
nothing. `REPO` defaults to `codedaptive/mootx01-ee`.

## The MiniLM ONNX package

`minilm-l6-v2-w60` has an ONNX package and no published Apple package:
`vocab.txt` and the `MiniLM-L6-v2/` directory (`MiniLM-L6-v2-r1_l256.onnx` over
`MiniLM-L6-v2.weights`), described by `encoder-models-minilm-onnx.json`. The
graph is the lab's three-plane pooled form (Float16 `input_high`, `input_mid`,
`input_low` and `attention_mask` in, `pooled` out), which `export-onnx.py`
cannot make, so the package is imported from a pinned lab artifact.

`build-all.sh --profile minilm` requires `--onnx-source DIR`, the lab artifact
directory, and `ONNX_PYTHON`, a python with the `onnx` package.
`import-onnx-source.py` checks the graph and weights in DIR against the
manifest's `ext.onnx_source` sha256 values and `vocab.txt` against
`tokenizer_hash`, copies the weights byte for byte, rewrites only the graph's
external-data locations to `ext.onnx_export.weights_file`, and refuses a graph
whose sha256 differs from `ext.onnx_export.graph_sha256`. Every check runs
before anything is written. `manifest_tools.py verify --platform onnx` then
checks `onnx/` under the output root, and the `manifest_tools.py pack-onnx`
subcommand packs it as the byte-reproducible
`<output-root>/minilm-l6-v2-w60-onnx.tar.gz`. `--onnx-only` builds this package
without the Core AI leg.
`manifest_tools.py pack-files --tarball TARBALL [--top TOP] FILE...` packs the
named plain files into a reproducible gzip'd tar, flat or under the one folder
TOP, with the same rules as `pack-onnx`: sorted members, owner 0/0 and a fixed
mtime. It refuses a tarball that already exists, a symlink and two files with
the same name.

`fetch-release.sh onnx <dest> minilm-l6-v2-w60` fetches the published package
named by the list's linux row, and `fetch-release.sh --required linux` installs
it with the other linux packages. `fetch-release.sh apple` refuses this model.

## Rebuild the retained MiniLM floor

The checked-in MiniLM Apple manifest preserves its original short revision and
historical form. The Core AI leg of a rebuild records its asset in the Apple
manifest it is given, so copy the checked-in manifest to an external location
first and direct the rebuild there; the export reads that file before it
replaces its `aimodel_dir` entry. The ONNX manifest is only read.

```bash
MINILM_OUTPUT_ROOT=/Volumes/llm_models/benchmark/work/encoder-models/minilm-l6-v2-w60
MINILM_MANIFEST_ROOT="$MINILM_OUTPUT_ROOT/manifests"
MINILM_SOURCE="$HOME/.cache/huggingface/hub/models--sentence-transformers--all-MiniLM-L6-v2/snapshots/1110a243fdf4706b3f48f1d95db1a4f5529b4d41"
MINILM_ONNX_SOURCE=<pinned lab artifact directory holding VEM-all-minilm-l6-onnx-fp16-mean-r1_l256.onnx and its .weights>

mkdir -p "$MINILM_MANIFEST_ROOT"
cp "$ENCODER_REPO_ROOT/tools/encoder-models/encoder-models-minilm-apple.json" \
  "$MINILM_MANIFEST_ROOT/encoder-models-apple.json"

COREAI_PYTHON=/path/to/coreai-torch/.venv/bin/python \
ONNX_PYTHON=/path/to/onnx/venv/bin/python \
PYTHON_BIN="$ENCODER_PYTHON" \
bash "$ENCODER_REPO_ROOT/tools/encoder-models/build-all.sh" \
  --profile minilm \
  --output-root "$MINILM_OUTPUT_ROOT" \
  --source-dir "$MINILM_SOURCE" \
  --onnx-source "$MINILM_ONNX_SOURCE" \
  --apple-manifest "$MINILM_MANIFEST_ROOT/encoder-models-apple.json" \
  --force
```

The override keeps the rebuild from changing the checked-in Apple floor record.

## Build the cross encoder

The cross encoder is a BERT sequence classifier. `--profile minilm-cross`
exports it with `--kind cross-encoder`: Int16 `input_ids` and
`token_type_ids` and a Float16 `attention_mask` of shape `[B, L]`, one static
entrypoint per shape as above, and one fp16 `logits` output of shape `[B]`. The pooler and
classifier stay inside the graph; the Rust runtime reads them from the same
safetensors (`bert.pooler.dense`, `classifier`). Model id
`ms-marco-minilm-l6-cross-v1`, artifacts `MsMarcoMinilmL6CrossV1-embed.aimodel` and `MsMarcoMinilmL6CrossV1-encode.aimodel` (the two-asset fp16 pair).

```bash
CROSS_OUTPUT_ROOT=/Volumes/llm_models/benchmark/work/encoder-models/ms-marco-minilm-l6-cross-v1
CROSS_SOURCE=<pinned snapshot of cross-encoder/ms-marco-MiniLM-L-6-v2 @ 233902d2…>

PYTHON_BIN="$ENCODER_PYTHON" \
bash "$ENCODER_REPO_ROOT/tools/encoder-models/build-all.sh" \
  --profile minilm-cross \
  --output-root "$CROSS_OUTPUT_ROOT" \
  --source-dir "$CROSS_SOURCE" \
  --force
```

The Swift kit tests that load the built classifier read
`MOOT_CROSS_ENCODER_ASSETS` set to that output root (its `apple/`) and skip
when it is unset. The runtime resolves the model through the same three slots as
the encoders under `<configuration>/models/ms-marco-minilm-l6-cross-v1/`.

## The Apple export form

The Apple asset is a Core AI export (`export-coreai.py`, or a two-asset export
packed by `manifest_tools.py pack-two-asset`). Both the sentence encoders and
the cross encoder export in fp16, with the pad masked by a finite `-1e4`
(`MASK_NEGATIVE` in `export-coreai.py`) so a masked score never overflows to
`-inf`.

The build-all two-asset guard is an integration test in
`tests/integration/test_build_all_two_asset_gate.py`, run by `make test-tools`.
Run the offline structural tests (the unit cases are in `manifest_tool_tests/`, the code they test in `encoder_manifest/`) with:

```bash
cd "$ENCODER_REPO_ROOT/tools/encoder-models"
PYTHONDONTWRITEBYTECODE=1 "$ENCODER_PYTHON" -m unittest -v test_manifest_tools.py
```
