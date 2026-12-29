#!/usr/bin/env python3
"""Generate the cross-encoder-nli-chunkmax-v2 sentence and chunk edge vectors from the committed tokenizer.

Usage: cross_encoder_tokenizer_edges_v2.py <cross_encoder_tokenizer_v1.json> <cross_encoder_tokenizer_edges_v2.json>
The tokenizer encodings and pair ids are those of cross_encoder_tokenizer_edges_v1.json (the same tokenizer); this file
adds the v2 splitter's packing, whose only change from v1 is the CJK enders.
"""
import json
import re
import sys

from tokenizers import Tokenizer


# Copied from the model lab's shared checker-text module (checker_text.split_sentences, the chunkmax-v2 rendering);
# the code is unchanged, the docstring reworded.
def split_sentences(text: str) -> list[str]:
    """Sentences of a passage: each line (cut at '\n') on its own, with a '\n' item between lines. Within a line the
    cut is after '.', '!' or '?' followed by white space, and after the CJK enders 。, ！, ？ or ； with no white space
    needed (white space after them is dropped); each ender stays on its sentence. ． and other full-width marks are not
    cuts."""
    out = []
    for line in text.split('\n'):
        out.extend(s for s in (x.strip() for x in re.split(r'(?<=[.!?])\s+|(?<=[。！？；])\s*', line)) if s)
        out.append('\n')
    out.pop()                                  # the '\n' after the last line
    return out if any(s != '\n' for s in out) else []


def pack_chunks(sentences: list[str], size: int, count) -> list[str]:
    """Whole sentences packed greedily into chunks of at most `size` units (count(sentence) -> units); a sentence
    longer than `size` is a chunk of its own. [''] for a passage with no text."""
    chunks, cur, n = [], [], 0
    for s in sentences or ['']:
        k = count(s)
        if cur and n + k > size:
            chunks.append(' '.join(cur))
            cur, n = [], 0
        cur.append(s)
        n += k
    chunks.append(' '.join(cur))
    return chunks


tok = Tokenizer.from_file(sys.argv[1])
tok.no_truncation()
tok.no_padding()
count = lambda text: len(tok.encode(text, add_special_tokens=False).ids)
long_sentence = 'antidisestablishmentarianism ' * 110 + 'end.'
cjk_long = '長い文です' * 120 + '。'
multiline = ['Dr. Smith went?! Yes.\r\nNext line.\n\nLast!', '\n \r\n\t',
             'One. Two!\u001cThree?\n四。終わり', long_sentence + '\nShort.',
             '四。終わり', '甲。　乙', 'a。。b', 'x．y', '問？答！済；了', 'a.b', '前。 後', '前。\t後。',
             '中文句子。English after! 日本語？最後；', '。', '；\n！', cjk_long + '次。' + cjk_long]
packing = [{'text': text, 'sentences': split_sentences(text),
            'chunks': pack_chunks(split_sentences(text), 400, count)} for text in multiline]
with open(sys.argv[2], 'w', encoding='utf-8') as out:
    json.dump({'packing': packing}, out, ensure_ascii=False, indent=2)
    out.write('\n')
