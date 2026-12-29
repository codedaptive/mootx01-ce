"""Writes arctic_span_split_v2.json, the shared vector of the Arctic selector span split (rule
arctic-span-split-v2).

Every case's spans come from the model lab's reference implementation, `shared/common/spans.py` `split`. Both ports split each case with
their own implementation (Swift `RuntimeArcticFactSelector.splitSource`, Rust `split_source`) and must return the
same scalar spans, or an error where the case says `error`.

Two vocabularies:
  vocab         the inline 33-entry vocab of the hand-written boundary cases (sentence stops, newlines, decimals,
                domains, literal special tokens, budget errors); id = index.
  arctic_vocab  the real Arctic vocab.txt, by repo-relative path and sha256 (tools/encoder-models/vocab/vocab.txt,
                the vocab every Arctic selector package ships). A case with "vocab": "arctic" uses it. These are the
                cases where the token count is not monotone in the prefix length: a 510-token text whose v1 split
                stopped short (a prefix ending inside "confirmed" counts more pieces than the whole word), a
                510-token text ending in a 120-letter word (one [UNK] whole, many pieces cut short), and texts that
                make the search widen its window, scan runs joined by non-ASCII whitespace, and mix scripts.
                Each at budgets 510, 64 and 7.

The texts are written here; no corpus text is copied in.

usage (the lab's Python environment, with its reference implementation shared/common/spans.py split at arctic-span-split-v2):
  KGF_LAB=<path to the model lab> <the lab's Python environment>/bin/python \\
      arctic_span_split_v2.py <this directory>
"""
import hashlib, json, os, sys, tempfile
from pathlib import Path
# The lab is named by KGF_LAB only: no default, so a run on a machine without it stops here.
if not os.environ.get('KGF_LAB'):
    sys.exit('KGF_LAB is not set: point it at the model lab')
LAB = Path(os.environ['KGF_LAB'])
# The lab root goes on sys.path and the modules import as the package shared.common, as the lab's own scripts
# import them (their intra-lab imports are package imports).
sys.path.insert(0, str(LAB))
from shared.common import spans as S
from shared.common import split_defect as D
OUT = Path(sys.argv[1])
REPO = OUT.resolve().parents[4]
ARCTIC_VOCAB = 'tools/encoder-models/vocab/vocab.txt'
assert S.SPAN_RULE_VERSION == 'arctic-span-split-v2', S.SPAN_RULE_VERSION

SMALL_VOCAB = ["[PAD]", "[UNK]", "[CLS]", "[SEP]", ".", "!", "?", ",", "。", "the", "cat", "##cat", "sat", "dog",
               "ran", "run", "on", "end", "main", "rs", "3", "14", "e", "g", "x", "example", "com", "cafe", "naive",
               "hello", "world", "日", "本"]
SMALL_CASES = [
    ('period_space_inside_window', 'the cat sat. the dog ran.', 5),
    ('exclamation_and_question', 'the cat ran! the dog sat? the end', 4),
    ('no_cut_inside_main_rs', 'run main.rs on the cat', 4),
    ('no_cut_inside_decimal', 'the 3.14 cat sat on the dog', 4),
    ('no_cut_inside_eg', 'e.g.x the cat sat', 5),
    ('no_cut_inside_domain', 'the example.com cat sat', 4),
    ('newline_after_space', 'the cat sat \nthe dog ran on the cat', 5),
    ('newline_after_period', 'hello world.\nthe dog ran on', 4),
    ('tab_after_period', 'the cat.\tthe dog ran', 4),
    ('cjk_full_stop_is_not_a_boundary', '日本。 日本。 日本。', 4),
    ('long_word_splits_mid_word', 'catcatcatcatcat', 3),
    ('period_before_no_break_space', 'the cat.\xa0the dog ran', 4),
    ('period_before_line_separator', 'the cat. the dog ran', 4),
    ('accented_and_combining', 'caf\u00e9 na\u00efve cafe\u0301 the cat sat', 3),   # precomposed, then e + U+0301
    ('empty_text', '', 5),
    ('exactly_limit_tokens', 'the cat sat', 3),
    ('limit_zero', 'the cat', 0, True),
    ('limit_511', 'the cat', 511),
    ('limit_2047', 'the cat', 2047, True),
    ('literal_sep_is_ordinary_text', 'the cat [SEP] the dog ran. the end', 4),
    ('literal_cls_and_pad_are_ordinary_text', '[CLS] the cat sat. [PAD] the dog', 3),
    ('literal_mask_and_unk_are_ordinary_text', 'the [MASK] cat. the [UNK] dog', 3),
]

# A meeting-note paragraph, cycled to 442 words and closed by "The venue is still not confirmed.": 510 tokens whole.
NOTE = ("Lena opened the weekly planning call at nine. The warehouse team said the new scanners arrive on Tuesday, "
        "and Omar asked who signs the delivery note. Priya will check the budget line for the spring trade show. "
        "Marco said the client wants the draft contract by the end of the month. ")
WHOLE_510 = ' '.join((NOTE * 30).split(' ')[:442]) + ' The venue is still not confirmed.'
# 509 one-token words, then one 120-letter word: a word over 100 characters is one [UNK], so the whole text is 510
# tokens, but a prefix that ends inside that word within its first 100 letters counts many pieces.
UNK_510 = ' '.join(['the'] * 509) + ' ' + 'qz' * 60
# 120 one-[UNK] words of 120 letters: 14,519 scalars for 120 tokens. Every budget's first search window
# (16 * limit + 64 scalars) still fits, so the window doubles before the search runs.
SPARSE = ' '.join(['qz' * 60] * 120)
# Words joined by no-break and ideographic spaces: whitespace to the tokenizer, but not the ASCII cuts the search
# binary-searches, so each line is one long run scanned position by position.
NBSP_RUNS = '\n'.join(' '.join(['the', 'warehouse', 'scanners', 'arrive', 'on', 'tuesday'] * 6)
                      + '　' + 'confirmed.' for _ in range(4))
MIXED = ('Zoë moved to São Paulo in 2019 — her café, "Ünïcødé", sells 抹茶 lattes 🍵. '
         'Her brother José lives in תל אביב and says naïve things.\r\nThe invoice INV-4127 is due Friday! '
         'Is the v3.14 build on example.com yet?\tNot confirmed.') * 6

ARCTIC_TEXTS = [
    ('whole_510_token_text', WHOLE_510, (510, 64, 7)),
    ('unk_word_ends_510_token_text', UNK_510, (510, 64, 7)),
    ('whole_510_token_text_three_times', WHOLE_510 * 3, (510, 64, 7)),
    ('whole_510_token_text_twice_by_newline', (WHOLE_510 + '\n') * 2, (510, 64)),
    ('unk_text_stop_unk_text_newline_note', UNK_510 + '. ' + UNK_510 + '\n' + WHOLE_510, (510, 64)),
    ('sparse_text_widens_the_window', SPARSE, (510, 64, 7)),
    ('runs_joined_by_non_ascii_whitespace', NBSP_RUNS, (510, 64, 7)),
    ('mixed_scripts_crlf_tab', MIXED, (510, 64, 7)),
]


def small_tokenizer(tmp: Path):
    vocab = tmp / 'vocab.txt'
    vocab.write_text('\n'.join(SMALL_VOCAB) + '\n', encoding='utf-8')
    return S.tokenizer(str(vocab))


def case(name, text, limit, tok, vocab=None, error=False):
    out = {'name': name, 'text': text, 'limit': limit}
    if vocab:
        out['vocab'] = vocab
    if error:
        try:
            S.split(text, limit, tok)
        except S.SplitError:
            out['error'] = True
            return out
        raise AssertionError(f'{name}: expected an error')
    spans = S.split(text, limit, tok)
    assert ''.join(text[a:b] for a, b in spans) == text, name
    assert all(S.content_tokens(text[a:b], tok) <= limit for a, b in spans), name
    out['spans'] = [[a, b] for a, b in spans]
    return out


def main() -> None:
    arctic_path = REPO / ARCTIC_VOCAB
    arctic_sha = hashlib.sha256(arctic_path.read_bytes()).hexdigest()
    assert arctic_sha == S.VOCAB_SHA256, arctic_sha
    arctic = S.tokenizer(str(arctic_path))
    # The defect this version fixes, shown on the vector's own texts: v1 stopped short of the whole text.
    assert S.content_tokens(WHOLE_510, arctic) == 510 and S.content_tokens(UNK_510, arctic) == 510
    assert len(D.split_v1(WHOLE_510, 510, arctic)) == 2 and S.split(WHOLE_510, 510, arctic) == [(0, len(WHOLE_510))]
    assert S.split(UNK_510, 510, arctic) == [(0, len(UNK_510))]
    with tempfile.TemporaryDirectory() as d:
        small = small_tokenizer(Path(d))
        cases = [case(c[0], c[1], c[2], small, error=len(c) > 3) for c in SMALL_CASES]
    for name, text, limits in ARCTIC_TEXTS:
        cases += [case(f'{name}_limit_{limit}', text, limit, arctic, vocab='arctic') for limit in limits]
    doc = {
        'description': (
            'Arctic selector span split conformance, rule arctic-span-split-v2. Written by arctic_span_split_v2.py '
            'from the reference generator shared/common/spans.py split; Swift RuntimeArcticFactSelector.splitSource and Rust split_source must '
            'return the same scalar spans. Tokenizer: BERT uncased WordPiece over `vocab` (id = index), or, for a '
            'case with "vocab": "arctic", over the Arctic vocab.txt at `arctic_vocab.path` (repo-relative), which '
            'the reader checks against `arctic_vocab.sha256` first. Literal special-token text in the source '
            '(`[SEP]`, `[CLS]`, `[PAD]`, `[UNK]`, `[MASK]`) is ordinary text, as Swift WordPieceTokenizer reads it: '
            '`[`, the word, `]`; the Rust split tokenizer declares those strings as special added tokens, as the '
            'shipped tokenizer.json does, and must still count them this way.'),
        'version': 2,
        'rule': S.SPAN_RULE_VERSION,
        'vocab': SMALL_VOCAB,
        'arctic_vocab': {'path': ARCTIC_VOCAB, 'sha256': arctic_sha},
        'cases': cases,
    }
    (OUT / 'arctic_span_split_v2.json').write_text(json.dumps(doc, indent=2, ensure_ascii=False) + '\n',
                                                   encoding='utf-8')
    print(f'{len(cases)} cases, {sum(len(c.get("spans", [])) for c in cases)} spans')


if __name__ == '__main__':
    main()
