"""Writes template_v4_conversion_v1.json (CONTRACT 2.0.0 C1b): how `mootx01 upgrade` converts a stored template
payload whose fields are v3 names into v4 fields.

Every `convert` case is a gold v3 label (each field's `value`) and `expected` is the model lab's shapes.py `to_v4` over
it: each slot takes the first filled v3 field in the template's `slot_map` (a field may feed two slots), each
`fixed` slot takes its word, each v3 field that fed no slot and is one of the template's `extras` is copied when
filled, and empty slots are omitted. "Filled" is non-empty after trimming, as to_v4 has it. Stored payloads carry
every field of their layout, empty ones as "", so each gold label is also given with its template's missing v3
fields present as "" (the `_with_empty_fields` cases); the result is the same.

Gold cases: two per template from KGF_RUNS/labelpipe/e4/*/*/grind/r2_extractor.jsonl; a template with
fewer than two there takes the rest from the other labelpipe runs, then KGF_RUNS/labels, as
template_projection_v2.py does. `already_v4` cases are payloads whose keys are all fields of the installed template:
the product leaves those fields unchanged (to_v4 is not a fixed point, so converting them twice would lose values).

The installed library is template_projection_v2_templates/ (templates-v4). Run template_projection_v2.py first.

usage (the lab's Python environment, the model lab at d00b8c3 or later; KGF_RUNS is the lab's runs folder,
template_projection_v2.py reads it at import):
  KGF_LAB=<path to the model lab> KGF_RUNS=<the lab's runs folder> <the lab's Python environment>/bin/python \
      template_v4_conversion_v1.py <this directory>
"""
import json, os, sys
from pathlib import Path
# The lab is named by KGF_LAB only: no default, so a run on a machine without it stops here.
if not os.environ.get('KGF_LAB'):
    sys.exit('KGF_LAB is not set: point it at the model lab')
LAB = Path(os.environ['KGF_LAB'])
sys.path.insert(0, str(LAB))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import shapes
from template_projection_v2 import gold_facts, v3specs, specs

OUT = Path(sys.argv[1])
gold = gold_facts()
cases = []
for t in sorted(specs):
    for i, f in enumerate(gold[t][:2]):
        v3 = {k: v['value'] for k, v in f['fields'].items()}
        base = {'template': t, 'gold_fact_id': f['fact_id'], 'gold_source': f['_source']}
        cases.append({'name': f'{t}_gold_{i + 1}', 'kind': 'convert', **base,
                      'fields': v3, 'expected': shapes.to_v4(t, v3)})
        padded = {k: v3.get(k, '') for k in v3specs[t]['fields']}
        cases.append({'name': f'{t}_gold_{i + 1}_with_empty_fields', 'kind': 'convert', **base,
                      'fields': padded, 'expected': shapes.to_v4(t, padded)})
    assert len(gold[t]) >= 2, t
# A field feeding two slots: occupation's employer is both the value (no role) and the qualifier.
cases.append({'name': 'occupation_employer_feeds_value_and_qualifier', 'kind': 'convert', 'template': 'occupation',
              'fields': {'subject': 'Ann', 'role': '', 'employer': 'Acme'},
              'expected': shapes.to_v4('occupation', {'subject': 'Ann', 'role': '', 'employer': 'Acme'})})
# The first FILLED source wins: a blank-only role falls through to the employer.
cases.append({'name': 'blank_source_falls_through', 'kind': 'convert', 'template': 'occupation',
              'fields': {'subject': 'Ann', 'role': '  ', 'employer': 'Acme'},
              'expected': shapes.to_v4('occupation', {'subject': 'Ann', 'role': '  ', 'employer': 'Acme'})})
# purchase: the fixed action is added; price, seller and recipient are extras.
cases.append({'name': 'purchase_fixed_action_and_extras', 'kind': 'convert', 'template': 'purchase',
              'fields': {'buyer': 'I', 'item': 'a bike', 'price': '$300', 'seller': '', 'date_as_written': 'May',
                         'recipient': ''},
              'expected': shapes.to_v4('purchase', {'buyer': 'I', 'item': 'a bike', 'price': '$300', 'seller': '',
                                                    'date_as_written': 'May', 'recipient': ''})})
# Already v4: every key is a field of the installed template, so the fields stay as they are.
cases.append({'name': 'already_v4_factoid', 'kind': 'already_v4', 'template': 'age',
              'fields': {'subject': 'Ann', 'value': '30', 'qualifier': ''},
              'expected': {'subject': 'Ann', 'value': '30', 'qualifier': ''}})
cases.append({'name': 'already_v4_converted_purchase', 'kind': 'already_v4', 'template': 'purchase',
              'fields': {'actor': 'I', 'action': 'bought', 'object': 'a bike', 'price': '$300'},
              'expected': {'actor': 'I', 'action': 'bought', 'object': 'a bike', 'price': '$300'}})
for c in cases:
    if c['kind'] == 'convert':
        assert set(c['fields']) - set(specs[c['template']]['fields']), c['name']
    else:
        assert set(c['fields']) <= set(specs[c['template']]['fields']), c['name']
vec = {
    'description': (
        'Stored template payload conversion, v3 field names to v4 fields (contract 2.0.0 C1b; mootx01 upgrade). '
        'Installed library: template_projection_v2_templates/ (the model lab\'s templates-v4), '
        'digest template-projection-v2. A payload is converted when some key is not a field of its installed '
        'template (kind convert): each slot_map slot takes the first source field whose value is non-empty after '
        'trimming (a field may feed two slots), each fixed slot takes its word, each template extra is copied when '
        'its value is non-empty after trimming, and every other key is dropped; values are copied untrimmed. '
        '`expected` is the model lab\'s shapes.py to_v4. A payload whose keys are all fields of its installed template '
        'is already v4 and keeps its fields (kind already_v4). Gold cases come from '
        'KGF_RUNS/labelpipe/e4/*/*/grind/r2_extractor.jsonl first, then the other labelpipe runs, then '
        'KGF_RUNS/labels (gold_source names the file). Written by template_v4_conversion_v1.py. Both ports '
        'read this file.'),
    'version': 1,
    'templates_directory': 'template_projection_v2_templates',
    'library_digest': 'template-projection-v2',
    'cases': cases,
}
(OUT / 'template_v4_conversion_v1.json').write_text(json.dumps(vec, indent=2, ensure_ascii=False) + '\n')
print(len(cases))
