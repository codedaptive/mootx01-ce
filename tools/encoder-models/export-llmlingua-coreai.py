#!/usr/bin/env python3
# Stays one file over 150 lines: its usage cannot be printed without numpy and the Core AI
# toolchain, so a split could not be proven to leave the CLI identical.
"""Export an LLMLingua-2 token classifier (Microsoft's mBERT or XLM-R
MeetingBank checkpoint) as the fp16 Neural Engine Core AI asset that
`LLMLinguaCoreAIBackend` loads for descriptor precision "fp16".

One asset, two fixed-shape entry points at length 512, sharing one copy of
the weights:

  embed_l512   the token-id lookup, built for the Neural Engine (placement
               is for the stack sample below to prove): it takes each id as
               two Float16 digits, input_hi and input_lo [1, 512], split on
               the host by ModelRuntimeKit's token-id split -> fp16
               embeddings [1, 512, hidden] (word + position + token type 0,
               LayerNorm). Both vocabularies (mBERT about 120,000 rows, XLM-R
               250,002) exceed 16-bit ids and the Neural Engine refuses Int32
               inputs, so the id arrives as digits.
  encode_l512  fp16 embeddings + Float16 attention_mask [1, 512]
               -> fp16 keep_logit [1, 512], the classifier's keep logit minus
               its drop logit; the backend turns it into the keep probability
               with a logistic in Double. The logit difference, not the
               probability, because fp16 steps by about 0.0005 near 1.0, which
               ties tokens the product ranks against each other; at a logit of
               7 the fp16 step is about 4e-6 in probability. One [1, 512]
               output so the engine's 32-element output alignment holds.

The encoder layers mask with a finite -1e4, never Hugging Face's mask: that
adds finfo(fp16).min, which overflows fp16 (max 65,504) and turns padded
rows into NaN. Fixed shapes only: no dynamic dimension, no `main`.

The export is checked against the float32 Hugging Face model on product-shaped
windows (right-padded, mBERT [CLS] 101 / [SEP] 102 / pad 0, XLM-R <s> 0 / </s> 2 / <pad> 1,
the tokenizer's own ids) run through the Core AI runtime with the
Neural Engine preferred. It fails unless keep decisions at 0.5 agree on
at least 99.5% of tokens (each window's agreement, averaged over windows) and every window's Spearman rank correlation (tied ranks
averaged) of the keep probabilities is at least 0.999. Placement on the engine is not measured here:
it is for a separate stack sample of a process running the asset (`ANERegionCallOpHandler`) to show.

Runs from the Core AI PyTorch environment (coreai-torch and its runtime). The
checkpoint is read from a local snapshot only; nothing is fetched.

  export-llmlingua-coreai.py SNAPSHOT_DIR OUT.aimodel [--check-text FILE]

Writes OUT.aimodel and OUT.export.json (source digests, asset digest, the
check figures). --check-text adds windows built from a plain-text file, one
paragraph per line, to the built-in fixture windows.
"""
from __future__ import annotations

import argparse
import asyncio
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
import torch
import transformers
from scipy.stats import spearmanr

sys.path.insert(0, str(Path(__file__).resolve().parent))
from coreai_optimize import coreai_optimize  # noqa: E402  (beside this script)
from token_id_split import TokenIdSplit  # noqa: E402  (beside this script)

LENGTH = 512
SOURCE_FILES = ("config.json", "tokenizer.json", "model.safetensors", "pytorch_model.bin",
                "sentencepiece.bpe.model", "vocab.txt")
# Fixture prose in distinct paragraphs, joined to several window lengths so
# short, half and full windows (and their padding) are all checked. The text
# is never repeated: repeated words get near-equal keep probabilities, and fp16
# rounding then reorders them, which reads as rank disagreement that real text
# does not show.
FIXTURE = [
    "The committee met on Tuesday to review the budget for the coming year. Maria said the transit line "
    "will not open before March, and the council asked for a revised estimate of 4.2 million dollars.",
    "Several members disagreed about the schedule, but nobody objected to the plan to hire two more "
    "engineers for the bridge inspection that the state requires every five years.",
    "Dev reported that the login service failed twice last week because a certificate expired on Sunday "
    "night; the on-call rotation now gets a reminder thirty days before any renewal date.",
    "Priya prefers green tea in the morning and coffee after lunch. She moved to Lisbon in 2019 and works "
    "remotely for a design studio in Toronto three days a week.",
    "The patient should not take more than 25 mg before breakfast, and the dose must stay below 30 mg "
    "until the follow-up appointment on the twelfth, according to Dr. Okafor.",
    "Quarterly revenue rose eleven percent to 48 million euros, driven by subscriptions in Germany and "
    "Spain, while hardware sales fell for the third quarter in a row.",
    "To reproduce the bug, open the settings page, switch the language to Japanese, then press back twice; "
    "the app crashes with a null pointer in the date formatter.",
    "Grandfather built the cabin by the lake in 1964 with lumber from the old mill. Every August the family "
    "still gathers there for a week of fishing, card games and long dinners on the porch.",
]
MIN_AGREEMENT = 0.995
MIN_SPEARMAN = 0.999
SPLIT = TokenIdSplit.HI_LO


class Embed(torch.nn.Module):
    def __init__(self, encoder):
        super().__init__()
        self.embeddings = encoder.embeddings

    def forward(self, input_hi, input_lo):
        ids = SPLIT.join([input_hi.to(torch.int64), input_lo.to(torch.int64)])
        return self.embeddings(input_ids=ids, token_type_ids=torch.zeros_like(ids))


class Encode(torch.nn.Module):
    def __init__(self, encoder, classifier):
        super().__init__()
        self.layers, self.classifier = encoder.encoder.layer, classifier

    def forward(self, embeddings, attention_mask):
        mask = (1.0 - attention_mask[:, None, None, :]) * -1e4
        hidden = embeddings
        for layer in self.layers:
            out = layer(hidden, attention_mask=mask)
            hidden = out[0] if isinstance(out, tuple) else out
        logits = self.classifier(hidden)
        return logits[..., 1] - logits[..., 0]


def digest(path: Path) -> str:
    h = hashlib.sha256()
    files = sorted(p for p in path.rglob("*") if p.is_file()) if path.is_dir() else [path]
    for f in files:
        if path.is_dir():
            h.update(str(f.relative_to(path)).encode())
        with open(f, "rb") as handle:
            for chunk in iter(lambda: handle.read(1 << 20), b""):
                h.update(chunk)
    return h.hexdigest()


def windows(tokenizer, is_xlm: bool, extra: list[str]) -> list[tuple[list[int], int]]:
    """Product-shaped windows: (padded ids, active count)."""
    bos, eos, pad = (0, 2, 1) if is_xlm else (101, 102, 0)
    texts = [" ".join(FIXTURE[:n]) for n in (1, 3, 5, len(FIXTURE))] + extra
    out = []
    for text in texts:
        body = tokenizer(text, add_special_tokens=False)["input_ids"][:LENGTH - 2]
        ids = [bos] + body + [eos]
        out.append((ids + [pad] * (LENGTH - len(ids)), len(ids)))
    return out


async def check(asset: Path, reference, cases) -> dict:
    import coreai.runtime as R
    from coreai.authoring import AIModelAsset
    options = R.SpecializationOptions.from_preferred_compute_unit_kind(R.ComputeUnitKind.neural_engine())
    agreement, spearman, worst = [], [], 0.0
    async with AIModelAsset.load(asset).executable(options) as executable:
        embed, encode = executable.load_function("embed_l512"), executable.load_function("encode_l512")
        for ids, n in cases:
            mask = np.array([[1] * n + [0] * (LENGTH - n)])
            planes = SPLIT.digits(ids)
            feed = {name: R.NDArray(np.array([plane], np.float16)) for name, plane in zip(SPLIT.input_names, planes)}
            hidden = (await embed(feed))["embeddings"]
            out = await encode({"embeddings": hidden, "attention_mask": R.NDArray(mask.astype(np.float16))})
            difference = out["keep_logit"].numpy().astype(np.float64).reshape(-1)[:n]
            got = 1 / (1 + np.exp(-difference))
            if not np.isfinite(got).all():
                raise SystemExit("export check: non-finite keep probability")
            with torch.no_grad():
                logits = reference(input_ids=torch.tensor([ids]), attention_mask=torch.tensor(mask)).logits
            want = torch.softmax(logits, -1)[0, :n, 1].numpy()
            worst = max(worst, float(np.abs(got - want).max()))
            agreement.append(float(np.mean((got >= 0.5) == (want >= 0.5))))
            spearman.append(float(spearmanr(got, want).statistic))
    return {"windows": len(cases), "max_abs_keep_diff": round(worst, 5),
            "keep_decision_agreement": round(float(np.mean(agreement)), 5),
            "min_spearman": round(min(spearman), 5)}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("snapshot", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--check-text", type=Path)
    args = parser.parse_args()
    if args.output.suffix != ".aimodel":
        raise SystemExit("output must end in .aimodel (Core AI saves the asset as a directory)")
    if args.output.exists():
        raise SystemExit(f"{args.output} exists; choose a new path")
    from coreai_torch import TorchConverter, get_decomp_table

    load = dict(local_files_only=True, attn_implementation="eager")
    model = transformers.AutoModelForTokenClassification.from_pretrained(args.snapshot, **load).eval()
    is_xlm = model.config.model_type == "xlm-roberta"
    if model.config.model_type not in ("bert", "xlm-roberta") or model.config.num_labels != 2:
        raise SystemExit(f"unsupported checkpoint: {model.config.model_type}, {model.config.num_labels} labels")
    half = transformers.AutoModelForTokenClassification.from_pretrained(args.snapshot, **load).eval().half()
    encoder = half.roberta if is_xlm else half.bert
    hidden = half.config.hidden_size

    converter = TorchConverter()
    program = torch.export.export(Embed(encoder).eval(),
        (torch.ones((1, LENGTH), dtype=torch.float16), torch.ones((1, LENGTH), dtype=torch.float16)))
    converter = converter.add_exported_program(program.run_decompositions(get_decomp_table()),
        input_names=list(SPLIT.input_names), output_names=["embeddings"], entrypoint_name="embed_l512")
    program = torch.export.export(Encode(encoder, half.classifier).eval(),
        (torch.ones((1, LENGTH, hidden), dtype=torch.float16), torch.ones((1, LENGTH), dtype=torch.float16)))
    converter = converter.add_exported_program(program.run_decompositions(get_decomp_table()),
        input_names=["embeddings", "attention_mask"], output_names=["keep_logit"], entrypoint_name="encode_l512")
    coreai_program = converter.to_coreai()
    coreai_core = coreai_optimize(coreai_program)
    coreai_program.save_asset(args.output)

    tokenizer = transformers.AutoTokenizer.from_pretrained(args.snapshot, local_files_only=True)
    extra = [line.strip() for line in args.check_text.read_text().splitlines() if line.strip()] if args.check_text else []
    figures = asyncio.run(check(args.output, model, windows(tokenizer, is_xlm, extra)))
    report = {
        "source": str(args.snapshot), "model_type": model.config.model_type, "hidden_size": hidden,
        "source_sha256": {name: digest(args.snapshot / name) for name in SOURCE_FILES if (args.snapshot / name).exists()},
        "asset_sha256": digest(args.output), "precision": "fp16",
        "entrypoints": ["embed_l512", "encode_l512"], "check": figures,
        "bars": {"keep_decision_agreement": MIN_AGREEMENT, "min_spearman": MIN_SPEARMAN},
        "coreai_core": coreai_core,
    }
    Path(str(args.output)[: -len(".aimodel")] + ".export.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(figures))
    if figures["keep_decision_agreement"] < MIN_AGREEMENT or figures["min_spearman"] < MIN_SPEARMAN:
        sys.exit("export check failed: see the .export.json beside the asset")


if __name__ == "__main__":
    main()
