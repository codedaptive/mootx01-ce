#!/usr/bin/env python3
"""Generate tokenizer and checker-text edge vectors from the committed tokenizer."""
import json
import re
import sys

from tokenizers import Tokenizer

# Copied from the model lab's shared checker-text module; the code is unchanged, the docstring reworded.
def split_sentences(text: str) -> list[str]:
    """Sentences of a passage as the checkers' references cut them (MiniCheck's sent_tokenize_with_newlines): each line
    on its own, a line cut after '.', '!' or '?' followed by white space, and a '\n' item between lines, which the
    chunk then carries as the reference's does. The references use nltk's sentence tokenizer, which the lab python does
    not carry (the lab's retired oracle validators use the same regex stand-in); the difference moves a chunk boundary
    by an abbreviation ("Dr. Smith"). Cutting at newlines matters: a passage with long lines and no '. ' would
    otherwise become one chunk too long for roberta's 512 tokens, with the claim cut off the end."""
    out = []
    for line in text.split('\n'):
        out.extend(s for s in (x.strip() for x in re.split(r'(?<=[.!?])\s+', line)) if s)
        out.append('\n')
    out.pop()                                  # the '\n' after the last line
    return out if any(s != '\n' for s in out) else []


def pack_chunks(sentences: list[str], size: int, count) -> list[str]:
    """Whole sentences packed greedily into chunks of at most `size` units (count(sentence) -> units), as the
    references do; a sentence longer than `size` is a chunk of its own. [''] for a passage with no text."""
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
texts = ['', ' ', '\n', '\r', 'a  b', 'a\tb\r\nc', 'é café',
         '\u0001\u0002\u0003', '[CLS] literal [SEP]', 'Dr. Smith went?! Yes.\nNext line.',
         'a b. c', '\u001cA.\u001dB!\u001eC?\u001fD', '😀😺 中文 日本語', long_sentence]
multiline = ['Dr. Smith went?! Yes.\r\nNext line.\n\nLast!', '\n \r\n\t',
             'One. Two!\u001cThree?\n四。終わり', long_sentence + '\nShort.']
encodings = [{'text': text, 'ids': tok.encode(text, add_special_tokens=False).ids} for text in texts]
packing = [{'text': text, 'sentences': split_sentences(text),
            'chunks': pack_chunks(split_sentences(text), 400, count)} for text in multiline]
pair_inputs = [('Hello world.', 'A claim.'), ('[CLS] x [SEP]', 'é 😀'), (long_sentence, 'The claim is true.')]
tok.enable_truncation(max_length=512, strategy='only_first')
pairs = [{'chunk': chunk, 'claim': claim, 'ids': tok.encode(chunk, claim, add_special_tokens=True).ids}
         for chunk, claim in pair_inputs]
with open(sys.argv[2], 'w', encoding='utf-8') as out:
    json.dump({'encodings': encodings, 'packing': packing, 'pairs': pairs}, out, ensure_ascii=False, indent=2)
    out.write('\n')
