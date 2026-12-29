"""Writes gliclass_metaspace_prompt_ids_v1.json, the shared GLiClass prompt ids over the Metaspace BPE fixture
gliclass_metaspace_tokenizer_v1.json, as HF `tokenizers` encodes them.

Run from this directory with a Python that has `tokenizers`:
python -I gliclass_metaspace_prompt_ids_v1.py
"""
import json

from tokenizers import Tokenizer

TOKENIZER = "gliclass_metaspace_tokenizer_v1.json"

CASES = [
    ("space_after_sep", ["person"], " the cat sat"),
    ("no_space_after_sep", ["person"], "the cat sat"),
    ("leading_spaces", ["person"], "  the hat"),
    ("trailing_spaces", ["person"], "the hat  "),
    ("double_spaces", ["person"], "the  cat   sat"),
    ("label_with_spaces", ["place of birth", "person"], "the cat"),
    ("label_with_edge_spaces", [" place of birth ", "person"], "on the hat"),
    ("multi_step_merges", ["person", "place"], "the person sat on the hat."),
    ("leftmost_tie", ["aa"], "aaa aaaa"),
    ("byte_fallback_ascii", ["person"], "the quiz"),
    ("byte_fallback_two_bytes", ["café"], "the café"),
    ("byte_fallback_three_bytes", ["person"], "日本 the hat"),
    ("unk_fused", ["person"], "the \U0001F600\U0001F600 hat"),
    ("unk_then_byte_fallback", ["person"], "\U0001F600é"),
    ("newline_and_tab", ["person"], "the\ncat\tsat"),
    ("empty_text", ["person", "place"], ""),
    ("added_token_text", ["person"], "<bos>the cat<eos>"),
]


def main():
    tokenizer = Tokenizer.from_file(TOKENIZER)
    tokenizer.no_truncation()
    tokenizer.no_padding()
    cases = []
    for name, labels, text in CASES:
        prompt = "".join("<<LABEL>>" + label for label in labels) + "<<SEP>>" + text
        ids = tokenizer.encode(prompt, add_special_tokens=True).ids
        cases.append({"name": name, "labels": labels, "text": text, "ids": ids})
    with open("gliclass_metaspace_prompt_ids_v1.json", "w", encoding="utf-8") as output:
        json.dump({"tokenizer": TOKENIZER, "cases": cases}, output, ensure_ascii=False, indent=1)
        output.write("\n")


main()
