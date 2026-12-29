import hashlib
import json
import sys
import unicodedata
from pathlib import Path

CASES = [
    ("json_template", '{"name": "", "age": "", "items": [""]}'),
    ("nuextract_layout", '<|input|>\n### Template:\n{\n    "fact": ""\n}\n### Text:\nAlice met Bob in Paris.\n\n<|output|>\n'),
    ("newlines", "a\n\nb\r\nc\n\n\n"),
    ("space_runs", "a  b   c    \n  d   "),
    ("tabs", "\tx\t\ty"),
    ("digits", "12345 3.14 2026-12-27 007"),
    ("punctuation", "Hello, world!!! (yes)... 'quoted' \"double\" ;:-_/\\"),
    ("contractions", "I'm you're it's we'll they'd I've DON'T"),
    ("non_ascii", "café naïve Zürich 日本語 Привет 😀 — “quotes”"),
    ("nfd_input", "cafe\u0301 Zu\u0308rich"),
    ("chat_markers", "<|im_start|>system\nYou are helpful.<|im_end|>\n<|im_start|>user\nHi<|im_end|>\n<|im_start|>assistant\n"),
    ("adjacent_markers", "<|endoftext|><|im_end|>x<tool_call>{}</tool_call><|fim_pad|>"),
    ("partial_marker", "<|im_star <|im_end"),
    ("vertical_tab_nel", "a\u000bb c\u0085d"),
    ("unicode_spaces", "a\u00a0b\u3000c\u2028d"),
    ("escaped_json", '{"k": "line\\nbreak \\"q\\""}'),
    ("marker_then_combining", "<|im_end|>\u0301x"),
    ("empty", ""),
]
MOOT_LORA_PROMPT_LIKE_CASES = []


def main():
    path = Path(sys.argv[1])
    raw = path.read_bytes()
    tokenizer = json.loads(raw)
    printable = set(range(33, 127)) | set(range(161, 173)) | set(range(174, 256))
    alphabet = {}
    extra = 0
    for byte in range(256):
        if byte in printable:
            alphabet[byte] = chr(byte)
        else:
            alphabet[byte] = chr(256 + extra)
            extra += 1
    cases = CASES + MOOT_LORA_PROMPT_LIKE_CASES
    mapped = ["".join(alphabet[b] for b in variant.encode("utf-8"))
              for _, text in cases for variant in (text, unicodedata.normalize("NFC", text))]
    def contained(token):
        return any(token in text for text in mapped)
    model = tokenizer["model"]
    model["vocab"] = {token: id for token, id in model["vocab"].items()
                      if token in alphabet.values() or contained(token)}
    model["vocab"].update({added["content"]: added["id"] for added in tokenizer["added_tokens"]})
    model["merges"] = [merge for merge in model["merges"]
                       if contained("".join(merge.split(" ")))]
    tokenizer["truncation"] = None
    directory = Path(__file__).resolve().parent
    fixture_path = directory / "nuextract_qwen_parity_v1.json"
    existing = {}
    if fixture_path.exists():
        existing = {case["name"]: case for case in json.loads(fixture_path.read_text(encoding="utf-8"))["cases"]}
    missing = [name for name, _ in cases if name not in existing]
    if missing:
        sys.stderr.write(
            f"no fixture row for {', '.join(missing)} in {fixture_path.name}: add a row with each case's name and "
            "text (ids [], decoded \"\") to that file, run the Rust test nuextract_qwen_full_file_matches_fixture in "
            "rust-providers/tests/integration/nuextract_qwen_full_file.rs (integration group: make test-one "
            "DIR=packages/kits/FactExtractionKit/rust-providers GROUP=integration) with MOOTX01_NUEXTRACT_TOKENIZER "
            "set to the full tokenizer this generator takes as its argument, "
            "copy each case's ids and decoded from its PARITY_FIXTURE line into the row, then run this generator again\n")
        sys.exit(1)
    rows = [{"name": name, "text": text, "ids": existing[name].get("ids", []),
             "decoded": existing[name].get("decoded", "")} for name, text in cases]
    for output, value in ((directory / "nuextract_qwen_tokenizer_mini_v1.json", tokenizer),
                          (fixture_path, {"tokenizer_sha256": hashlib.sha256(raw).hexdigest(), "cases": rows})):
        with output.open("w", encoding="utf-8") as stream:
            json.dump(value, stream, ensure_ascii=True, indent=1)
            stream.write("\n")


if __name__ == "__main__":
    main()
