"""Module constants shared by the manifest record, coverage and digest code."""

from __future__ import annotations

import re


SHA256_RE = re.compile(r"^[0-9a-f]{64}$")
DIRECTORY_HASH_ALGORITHM = "mootx01-directory-sha256-v1"
DIRECTORY_HASH_DOMAIN = b"mootx01-directory-sha256-v1\0"

# A two-asset Core AI export runs as two programs, the embed program and then
# the encode program, and ships as two asset folders beside vocab.txt named
# <A>-embed.aimodel and <A>-encode.aimodel. The loader reads exactly these
# names, so every writer and checker takes the suffixes from here.
EMBED_ASSET_SUFFIX = "-embed.aimodel"
ENCODE_ASSET_SUFFIX = "-encode.aimodel"

# The cross encoder's static shapes, one entrypoint per rows/length pair
# (CROSSENCODER_SPEC 5.11). Both export scripts derive their (rows, length)
# sizes from this ladder through shape_size: export-coreai.py in this order,
# export-onnx.py sorted. The export record names them bare; each asset carries
# them behind its function prefix, so the embed asset holds embed_r1_l32 and
# the encode asset encode_r1_l32, and the loader chains the two by shape.
SHAPE_LADDER = ("r1_l32", "r1_l64", "r16_l128", "r64_l128", "r16_l256", "r1_l512")
EMBED_FUNCTION_PREFIX = "embed_"
ENCODE_FUNCTION_PREFIX = "encode_"

CLASSIFIER_COREAI_ASSET = "model.aimodel"
CLASSIFIER_ONNX_GRAPH = "model.onnx"
CLASSIFIER_RECEIPT_SUFFIX = ".export-receipt.json"
CLASSIFIER_TOKENIZER = "tokenizer.json"
