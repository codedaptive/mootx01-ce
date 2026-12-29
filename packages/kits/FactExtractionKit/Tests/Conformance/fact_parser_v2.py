"""Writes the cases of fact_parser_v2.json (CONTRACT 2.0.0 C5 v2): the fixed no-model parser check.

Each case is one finder-list entry: a template, the span text, and a raw Tiny output for that template's prompt.
Both ports run it through `SelectedTinyFactExtractor` with a stub selector (one span, the whole text; one list
entry, the template, no variant, confidence 1) and a stub generator that answers `raw`. `accepted` is the stored
candidates in order, each its v4 payload `fields`, its `evidence` quote and its projected `subject`, `predicate`
and `object`; `reasons` is the result's rejected-reason list in order.

Per template: well formed, wrong key, extra alias, non-string value, ungrounded, partial-word match, missing
required field, an empty row, a whitespace-only row (every asked field blank after trimming Unicode White_Space,
which is "nothing here" exactly like the empty row), `[]`, incomplete output; plus extras (templates with extras), fixed field
(purchase), invalid birthday date (birthday), and grounding, evidence and length edges on a few templates.

The expected results are generated from the Swift implementation, which is ground truth: this script
writes the cases with empty `accepted`/`reasons`, then
  FACT_PARSER_V2_WRITE=1 make test-one DIR=packages/kits/FactExtractionKit \\
      SWIFT_TEST_ARGS="--filter FactParserV2ConformanceTests"
fills them in from Swift. The Rust port must then match the file as written.

usage (any Python 3):
  python3 fact_parser_v2.py <this directory>
"""
import json, sys
from pathlib import Path
OUT = Path(sys.argv[1])
TDIR = OUT / 'template_projection_v2_templates'
specs = {p.stem: json.loads(p.read_text()) for p in sorted(TDIR.glob('*.json'))}
assert len(specs) == 40

# Distinct grounded words, one per prompt field; each occurs once in the span as whole words.
WORDS = ['Maya', 'Lisbon harbor', 'the blue bicycle', 'Tuesday', 'the north office', 'approved', 'twelve dollars',
         'the vendor', 'Priya', 'the staging cluster', 'invoice 4417', 'weekly']
SPECIAL = {'birthday': {'value': 'June 14'}, 'age': {'value': '34'}}


def key(spec):
    return spec.get('model_list_alias') or spec['template']


def prompt_fields(spec):
    return [f for f in spec['fields'] if f not in spec.get('fixed', {})]


def alias(spec, field):
    return spec.get('model_field_aliases', {}).get(field, field)


def filled(spec):
    values = {}
    for i, field in enumerate(prompt_fields(spec)):
        values[field] = SPECIAL.get(spec['template'], {}).get(field, WORDS[i % len(WORDS)])
    return values


def span(values):
    return 'Yesterday, ' + '; '.join(f'{v} came up' for v in values.values()) + '. Russian tea was served.'


def output(spec, rows):
    return json.dumps({key(spec): rows}, ensure_ascii=False)


def row(spec, values, **edits):
    out = {alias(spec, f): values.get(f, '') for f in prompt_fields(spec)}
    out.update(edits)
    return out


cases = []


def case(name, spec, text, raw):
    cases.append({'name': f"{spec['template']}:{name}", 'template': spec['template'], 'text': text, 'raw': raw,
                  'accepted': [], 'reasons': []})


for name, spec in specs.items():
    values = filled(spec)
    text = span(values)
    first = prompt_fields(spec)[0]
    required = [f for f in spec['required_fields'] if f in values]
    case('well_formed', spec, text, output(spec, [row(spec, values)]))
    case('wrong_key', spec, text, json.dumps({key(spec) + ' list': [row(spec, values)]}))
    case('extra_alias', spec, text, output(spec, [row(spec, values, **{'Extra field': ''})]))
    case('non_string_value', spec, text, output(spec, [row(spec, values, **{alias(spec, first): 7})]))
    case('ungrounded', spec, text, output(spec, [row(spec, values, **{alias(spec, first): 'Zanzibar'})]))
    # "Russia" occurs in the span only inside "Russian".
    case('partial_word', spec, text, output(spec, [row(spec, values, **{alias(spec, first): 'Russia'})]))
    if required:
        case('missing_required', spec, text, output(spec, [row(spec, values, **{alias(spec, required[0]): ''})]))
    case('empty_row', spec, text, output(spec, [row(spec, {})]))
    # Every asked field blank after trimming White_Space (space, tab, newline, no-break space): no fact, no refusal.
    blanks = [' ', '\t', '\u00a0', ' \n ']
    case('whitespace_row', spec, text, output(spec, [row(spec, {f: blanks[i % len(blanks)]
                                                               for i, f in enumerate(prompt_fields(spec))})]))
    case('empty_list', spec, text, output(spec, []))
    case('incomplete_output', spec, text, output(spec, [row(spec, values)])[:-3])
    # Two rows: the first refused, the second kept, so one refusal does not drop its neighbours.
    case('mixed_rows', spec, text, output(spec, [row(spec, values, **{alias(spec, first): 'Zanzibar'}),
                                                 row(spec, values)]))
    if spec.get('extras'):
        only = {f: v for f, v in values.items() if f in spec['extras'] or f in spec['required_fields']
                or f in ('subject', 'actor')}
        case('extras', spec, text, output(spec, [row(spec, only)]))
    if spec.get('fixed'):
        fixed_field, word = next(iter(spec['fixed'].items()))
        case('fixed_field_absent', spec, text, output(spec, [row(spec, values)]))
        case('fixed_field_present', spec, text, output(spec, [row(spec, values, **{alias(spec, fixed_field): word})]))
    if name == 'birthday':
        case('invalid_birthday_date', spec, 'Maya said Acme: 30th was busy.',
             output(spec, [row(spec, {'subject': 'Maya', 'value': '30th'})]))

occupation = specs['occupation']
edges = [
    # Whitespace runs collapse and case folds to lower case on both sides.
    ('whitespace_and_case', 'MAYA   works as a NURSE at  Acme General.',
     {'subject': 'maya', 'value': 'nurse', 'qualifier': 'acme general'}),
    # Punctuation is not a word character: "Acme," grounds "Acme".
    ('punctuation_boundary', 'Maya works at Acme, as a nurse.', {'subject': 'Maya', 'value': 'nurse', 'qualifier': 'Acme'}),
    # A value that starts with a non-word character still needs a non-word character before it.
    ('leading_symbol_boundary', 'Maya pays $300 monthly; Maya earned x$300 once.',
     {'subject': 'Maya', 'value': '$300', 'qualifier': ''}),
    ('leading_symbol_glued', 'Maya earned x$300 once.', {'subject': 'Maya', 'value': '$300', 'qualifier': ''}),
    # Full lower-case mapping, not case folding: "STRASSE" does not ground "Straße" (the lab's casefold would).
    ('lowercase_not_casefold', 'Maya lives on STRASSE 9.', {'subject': 'Maya', 'value': 'Straße 9', 'qualifier': ''}),
    ('unicode_word_boundary', 'Zoë works at Café Lumière in São Paulo.',
     {'subject': 'Zoë', 'value': 'Café', 'qualifier': 'São Paulo'}),
    ('unicode_partial_word', 'Zoë works at Cafés Lumière.', {'subject': 'Zoë', 'value': 'Café', 'qualifier': ''}),
    ('digit_boundary', 'Room 12 hosts Maya, not room 123.', {'subject': 'Maya', 'value': 'room 12', 'qualifier': ''}),
    ('underscore_is_a_word_character', 'Maya set max_retry=3.', {'subject': 'Maya', 'value': 'max', 'qualifier': ''}),
    # A later whole-word occurrence grounds even when an earlier partial one exists; evidence uses the whole word.
    ('later_whole_word', 'Russian Maya went to Russia.', {'subject': 'Maya', 'value': 'Russia', 'qualifier': ''}),
    ('whitespace_only_value', 'Maya works as a nurse.', {'subject': 'Maya', 'value': 'nurse', 'qualifier': '   '}),
    ('field_too_long', 'Maya works as ' + ('a very senior principal staff engineer ' * 7) + 'today.',
     {'subject': 'Maya', 'value': ('a very senior principal staff engineer ' * 7).strip(), 'qualifier': ''}),
    ('evidence_too_wide', 'Maya is here. ' + ('Filler words keep going on and on. ' * 20) + 'She is a nurse.',
     {'subject': 'Maya', 'value': 'nurse', 'qualifier': ''}),
]
for name, text, values in edges:
    case(name, occupation, text, output(occupation, [row(occupation, values)]))
# Two rows of the same fact: the second is a duplicate and is neither stored nor refused.
case('duplicate_rows', occupation, 'Maya works as a nurse.',
     output(occupation, [row(occupation, {'subject': 'Maya', 'value': 'nurse', 'qualifier': ''})] * 2))
case('not_an_object_root', occupation, 'Maya works as a nurse.', json.dumps([{'subject': 'Maya'}]))
case('list_value_not_a_list', occupation, 'Maya works as a nurse.', json.dumps({key(occupation): {'subject': 'Maya'}}))
case('two_keys', occupation, 'Maya works as a nurse.',
     json.dumps({key(occupation): [], 'age': []}))
case('row_not_an_object', occupation, 'Maya works as a nurse.', json.dumps({key(occupation): ['Maya']}))

assert len({c['name'] for c in cases}) == len(cases)
doc = {
    'description': __doc__.split('\n\nusage')[0],
    'version': 1,
    'templates_directory': 'template_projection_v2_templates',
    'cases': cases,
}
(OUT / 'fact_parser_v2.json').write_text(json.dumps(doc, indent=1, ensure_ascii=False) + '\n')
print(len(cases), 'cases')
