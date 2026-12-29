"""Writes tiny_prompt_v2.json (CONTRACT 2.0.0 C5 v2).

Every templates-v4 template rendered by the model lab's reference implementation, `shared/common/tiny_prompt.py` `render` over three spans: one
with non-ASCII text (accents, CJK, emoji, a combining mark, right-to-left script), one of code (quotes, backslashes,
braces, tabs), and one long span. Both ports render each case with `SelectedTinyFactExtractor.render` over
`template_projection_v2_templates/` (templates-v4 byte for byte) and must match `prompt` byte for byte.
`prefix` is `tiny_prompt.prefix` for the span: the part every entry on the span shares.

usage (the lab's Python environment, its reference implementation at e3bca4d or later: templates-v4 with pattern):
  KGF_LAB=<path to the model lab> <the lab's Python environment>/bin/python \
      tiny_prompt_v2.py <this directory>
"""
import json, os, sys
from pathlib import Path
# The lab is named by KGF_LAB only: no default, so a run on a machine without it stops here.
if not os.environ.get('KGF_LAB'):
    sys.exit('KGF_LAB is not set: point it at the model lab')
LAB = Path(os.environ['KGF_LAB'])
# The lab root goes on sys.path and the modules import as the package shared.common, as the lab's own scripts
# import them (their intra-lab imports are package imports).
sys.path.insert(0, str(LAB))
from shared.common import tiny_prompt
OUT = Path(sys.argv[1])
library = tiny_prompt.library(OUT / 'template_projection_v2_templates')
assert len(library) == 40 and library == tiny_prompt.library()

LONG = ' '.join(
    f'Entry {i}: Priya met the vendor in Lisbon on 2026-0{i % 9 + 1}-1{i % 10} and agreed to pay ${100 + i * 7} '
    f'for the second batch; the invoice number is INV-{4000 + i}, and she said the deadline moves to Friday.'
    for i in range(14))
SPANS = [
    {'name': 'unicode',
     'text': 'Zoë moved to São Paulo in 2019 — her café, "Ünïcødé", sells 抹茶 lattes 🍵. '
             'Her brother José lives in תל אביב and says naïve things.'},
    {'name': 'code',
     'text': 'def load(path):\n\tconfig = json.loads(open(path).read())  # {"key": "value"}\n'
             '\treturn config.get("timeout", 30) * 2 \\\n\t\tif config else None\n'},
    {'name': 'long', 'text': LONG},
]
assert len(LONG) > 2000

cases = [{'template': name, 'span': span['name'], 'prompt': tiny_prompt.render(spec, span['text'])}
         for name, spec in library.items() for span in SPANS]
doc = {
    'description': __doc__.split('\n\nusage')[0],
    'version': 1,
    'templates_directory': 'template_projection_v2_templates',
    'spans': [dict(span, prefix=tiny_prompt.prefix(span['text'])) for span in SPANS],
    'cases': cases,
}
(OUT / 'tiny_prompt_v2.json').write_text(json.dumps(doc, indent=1, ensure_ascii=False) + '\n')
print(len(cases), 'cases')
