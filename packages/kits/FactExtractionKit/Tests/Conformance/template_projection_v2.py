"""Writes template_projection_v2.json and template_projection_v2_templates/ (CONTRACT 2.0.0 C1, C1b, C15 v2).

The templates are the model lab's templates-v4/ copied byte for byte: 40 schema_version 2 templates, each a factoid
or a fact (shapes.py `v4_spec`). Every case is a filled v4 template; its fields are a gold v3 label converted by
shapes.py `to_v4`, and its expected triple is projection.py `project` over those fields, subject and object then
normalised as the product's CanonicalFactNormalizer.normalizedText / normalize_text do (NFC, control characters
other than whitespace dropped, whitespace runs collapsed).

Gold cases: two per template from the E4 r2_extractor.jsonl files; a template with fewer than two there takes the
rest from the other labelpipe runs' r2_extractor.jsonl, then from KGF_RUNS/labels (E4 holds gold for
32 of the 40 templates, and one fact each for birthday and physical). `pattern` has no gold cases: the AI model lab
added it (lab commit e3bca4d) after the gold cases were picked, so a rerun skips it. Each case records its source file. The lab runs keep growing, so a rerun can pick
different fallback cases; the committed vector is the fixture, and every case's expected triple is recomputed from
its own fields either way.

`library_cases` pin load-time validation of a schema_version 2 library: the schema version, the shape, the fixed
and slot maps, and the projection block. Each case edits the 40-template library as it states.

usage (the lab's Python environment, the model lab with pattern in templates-v4, e3bca4d or later;
KGF_RUNS is the lab's runs folder, the one holding labelpipe/ and labels/):
  KGF_LAB=<path to the model lab> KGF_RUNS=<the lab's runs folder> <the lab's Python environment>/bin/python \
      template_projection_v2.py <this directory>
"""
import json, os, sys, unicodedata, shutil
from pathlib import Path
# The lab is named by KGF_LAB only: no default, so a run on a machine without it stops here.
if not os.environ.get('KGF_LAB'):
    sys.exit('KGF_LAB is not set: point it at the model lab')
LAB = Path(os.environ['KGF_LAB'])
# The runs folder is named by KGF_RUNS only, for the same reason: no default, so a run without it stops here.
if not os.environ.get('KGF_RUNS'):
    sys.exit('KGF_RUNS is not set: point it at the lab\'s runs folder')
RUNS = Path(os.environ['KGF_RUNS'])
sys.path.insert(0, str(LAB))
import projection, shapes
OUT = Path(sys.argv[1])
tdir = OUT / 'template_projection_v2_templates'
if tdir.exists(): shutil.rmtree(tdir)
tdir.mkdir()
for p in sorted(shapes.V4.glob('*.json')):
    shutil.copyfile(p, tdir / p.name)
specs = {p.stem: json.loads(p.read_text()) for p in tdir.glob('*.json')}
v3specs = {p.stem: json.loads(p.read_text()) for p in shapes.V3.glob('*.json')}
assert len(specs) == 40 and all(s['schema_version'] == 2 for s in specs.values())
assert all(not projection.guarantee(s) for s in specs.values())


def norm(v):
    v = unicodedata.normalize('NFC', v)
    v = ''.join(c for c in v if unicodedata.category(c) != 'Cc' or c.isspace())
    return ' '.join(v.split())


E4 = sorted((RUNS / 'labelpipe/e4').glob('*/*/grind/r2_extractor.jsonl'))
OTHER = [p for p in sorted((RUNS / 'labelpipe').rglob('r2_extractor.jsonl')) if p not in E4]


def gold_facts():
    """template -> gold v3 facts, E4 first, then the other labelpipe runs, then KGF_RUNS/labels."""
    gold = {}
    for path in E4 + OTHER:
        for line in path.read_text().splitlines():
            if not line.strip(): continue
            f = json.loads(line)
            t = f.get('template')
            if t not in v3specs or not set(f['fields']) <= set(v3specs[t]['fields']): continue
            if any(not isinstance(v, dict) or not isinstance(v.get('value'), str) for v in f['fields'].values()): continue
            f['_source'] = str(path.relative_to(RUNS))
            gold.setdefault(t, []).append(f)
    for path in sorted((RUNS / 'labels').rglob('*.jsonl')):
        for line in path.read_text().splitlines():
            try: row = json.loads(line)
            except ValueError: continue
            if not isinstance(row, dict) or 'row_id' not in row: continue
            for i, fact in enumerate(row.get('facts') or []):
                t = fact.get('template')
                if t not in v3specs or len(gold.get(t, [])) >= 12: continue
                fields = fact.get('fields') or {}
                if not set(fields) <= set(v3specs[t]['fields']) or not all(isinstance(v, str) for v in fields.values()):
                    continue
                gold.setdefault(t, []).append({'fact_id': f"{row['row_id']}#{i}", 'template': t,
                    'fields': {k: {'value': v} for k, v in fields.items()}, '_source': str(path.relative_to(RUNS))})
    return gold


def case(name, template, fields, fact_id=None):
    s, p, o = projection.project(specs[template], fields)
    c = {'name': name, 'template': template, 'fields': fields,
         'expected': {'subject': norm(s), 'predicate': p, 'object': norm(o)}}
    if fact_id: c['gold_fact_id'] = fact_id
    return c


if __name__ == '__main__':
    gold = gold_facts()
    cases = []
    for t in sorted(specs):
        # pattern has no gold cases (see the module comment).
        if t == 'pattern': continue
        picked = 0
        for f in gold[t]:
            v4 = shapes.to_v4(t, {k: v['value'] for k, v in f['fields'].items()})
            c = case(f'{t}_gold_{picked + 1}', t, v4, f['fact_id'])
            c['gold_source'] = f['_source']
            if not c['expected']['subject'] or not c['expected']['object']: continue
            cases.append(c); picked += 1
            if picked == 2: break
        assert picked == 2, t

    def find(t, pred):
        for f in gold[t]:
            v3 = {k: v['value'] for k, v in f['fields'].items()}
            if pred(v3): return f['fact_id'], shapes.to_v4(t, v3)
        return None, None

    NEG, POS = projection.NEGATIVE, projection.POSITIVE
    extra = [
        ('preference_polarity_positive', 'preference', lambda x: projection.norm(x.get('polarity')) in POS),
        ('preference_polarity_negative', 'preference', lambda x: projection.norm(x.get('polarity')) in NEG),
        ('preference_polarity_other', 'preference',
         lambda x: x.get('polarity') and projection.norm(x.get('polarity')) not in POS + NEG),
        ('occupation_with_employer', 'occupation', lambda x: bool(x.get('employer'))),
        ('occupation_without_employer', 'occupation', lambda x: not x.get('employer') and bool(x.get('role'))),
        ('education_with_school', 'education', lambda x: bool(x.get('school'))),
        ('education_without_school', 'education', lambda x: not x.get('school') and bool(x.get('degree'))),
        ('issue_without_affected', 'issue', lambda x: not x.get('affected')),
    ]
    for name, t, pred in extra:
        fid, fields = find(t, pred)
        assert fields is not None, name
        cases.append(case(name, t, fields, fid))
    # The polarity rule compares the normalised qualifier: mixed case and inner whitespace runs.
    cases.append(case('preference_polarity_normalised', 'preference',
                      {'subject': 'Ana', 'value': 'green tea', 'qualifier': '  Do   NOT like '}))
    # A fact's subject is its actor, else its object, else its action: the first NON-EMPTY listed slot.
    cases.append(case('fact_subject_falls_to_object', 'issue', {'object': 'the build', 'action': 'hangs', 'actor': ''}))
    cases.append(case('fact_subject_falls_to_action', 'issue', {'action': 'the build hangs'}))
    # purchase's action is the fixed word "bought": the object when filled, else the action itself.
    cases.append(case('purchase_with_object', 'purchase', {'actor': 'I', 'action': 'bought', 'object': 'a bike'}))
    cases.append(case('purchase_action_only', 'purchase', {'actor': 'I', 'action': 'bought', 'price': '$300'}))
    # An extra never reaches the triple.
    cases.append(case('extras_stay_out_of_the_triple', 'issue',
                      {'object': 'the build', 'action': 'hangs', 'fix': 'clear the cache', 'workaround': 'retry'}))

    iss = specs['issue']['projection']
    lib_cases = [
        # schema version: one library, one version, and the version is 2.
        {'name': 'valid_library', 'edit': {}, 'error': None},
        {'name': 'every_template_schema_version_1', 'edit': {'*': {'schema_version': 1}},
         'error': {'case': 'unsupportedSchemaVersion', 'template': 'age', 'version': 1}},
        {'name': 'one_template_schema_version_1', 'edit': {'purchase': {'schema_version': 1}},
         'error': {'case': 'mixedSchemaVersions', 'versions': [1, 2]}},
        # shape: fields are the shape's slots in order, then the extras; required fields are the shape's.
        {'name': 'factoid_slots_out_of_order', 'edit': {'age': {'fields': ['value', 'subject', 'qualifier']}},
         'error': {'case': 'shapeFields', 'template': 'age'}},
        {'name': 'fact_missing_a_slot', 'edit': {'issue': {
            'fields': [f for f in specs['issue']['fields'] if f != 'where'],
            'field_types': {f: 'string' for f in specs['issue']['fields'] if f != 'where'},
            'model_field_aliases': {k: v for k, v in specs['issue']['model_field_aliases'].items() if k != 'where'}}},
         'error': {'case': 'shapeFields', 'template': 'issue'}},
        {'name': 'extra_not_listed', 'edit': {'purchase': {'extras': ['price', 'seller']}},
         'error': {'case': 'shapeFields', 'template': 'purchase'}},
        {'name': 'factoid_value_not_required', 'edit': {'age': {'required_fields': ['subject']}},
         'error': {'case': 'shapeRequired', 'template': 'age'}},
        {'name': 'fact_extra_required', 'edit': {'issue': {'required_fields': ['action', 'actor']}},
         'error': {'case': 'shapeRequired', 'template': 'issue'}},
        # fixed: names only slots, each with a non-empty word; slot_map: slots that are not fixed, non-empty lists.
        {'name': 'fixed_names_an_extra', 'edit': {'purchase': {'fixed': {'action': 'bought', 'price': 'free'}}},
         'error': {'case': 'fixedField', 'template': 'purchase', 'field': 'price'}},
        {'name': 'fixed_word_empty', 'edit': {'purchase': {'fixed': {'action': ' '}}},
         'error': {'case': 'fixedField', 'template': 'purchase', 'field': 'action'}},
        {'name': 'slot_map_names_a_non_slot', 'edit': {'age': {'slot_map': {'subject': ['subject'], 'age': ['age']}}},
         'error': {'case': 'slotMap', 'template': 'age', 'slot': 'age'}},
        {'name': 'slot_map_feeds_a_fixed_slot', 'edit': {'purchase': {'slot_map': {
            **specs['purchase']['slot_map'], 'action': ['item']}}},
         'error': {'case': 'slotMap', 'template': 'purchase', 'slot': 'action'}},
        {'name': 'slot_map_empty_source_list', 'edit': {'age': {'slot_map': {'subject': [], 'value': ['age']}}},
         'error': {'case': 'slotMap', 'template': 'age', 'slot': 'subject'}},
        # projection over slots (C15 v2): a missing block, a subject, object or when field that is not a
        # slot, a predicate outside the catalog, and a projection that cannot guarantee a fact are refused.
        {'name': 'missing_block', 'edit': {'issue': {'projection': None}},
         'error': {'case': 'projectionMissing', 'template': 'issue'}},
        {'name': 'unknown_subject_field', 'edit': {'issue': {'projection': {
            'subject': ['owner', 'action'], 'predicates': iss['predicates']}}},
         'error': {'case': 'projectionField', 'template': 'issue', 'field': 'owner'}},
        {'name': 'unknown_object_field', 'edit': {'issue': {'projection': {
            'subject': iss['subject'], 'predicates': [{'predicate': 'other_fact', 'object': 'severity'}] + iss['predicates']}}},
         'error': {'case': 'projectionField', 'template': 'issue', 'field': 'severity'}},
        {'name': 'unknown_when_field', 'edit': {'preference': {'projection': {'subject': ['subject'], 'predicates': [
            {'predicate': 'prefers', 'object': 'value', 'when': {'field': 'mood', 'in': ['like']}},
            {'predicate': 'other_fact', 'object': 'value'}]}}},
         'error': {'case': 'projectionField', 'template': 'preference', 'field': 'mood'}},
        {'name': 'predicate_outside_catalog', 'edit': {'issue': {'projection': {
            'subject': iss['subject'], 'predicates': [{'predicate': 'has_problem', 'object': 'action'}]}}},
         'error': {'case': 'projectionPredicate', 'template': 'issue', 'predicate': 'has_problem'}},
        {'name': 'last_subject_not_required', 'edit': {'issue': {'projection': {
            'subject': ['action', 'actor'], 'predicates': iss['predicates']}}},
         'error': {'case': 'projectionGuarantee', 'template': 'issue'}},
        {'name': 'no_unconditional_required_object', 'edit': {'issue': {'projection': {
            'subject': iss['subject'], 'predicates': [{'predicate': 'other_fact', 'object': 'outcome'}]}}},
         'error': {'case': 'projectionGuarantee', 'template': 'issue'}},
        {'name': 'conditional_required_object_only', 'edit': {'preference': {'projection': {'subject': ['subject'],
            'predicates': [{'predicate': 'prefers', 'object': 'value', 'when': {'field': 'qualifier', 'in': ['like']}}]}}},
         'error': {'case': 'projectionGuarantee', 'template': 'preference'}},
        {'name': 'empty_subject_list', 'edit': {'issue': {'projection': {'subject': [], 'predicates': iss['predicates']}}},
         'error': {'case': 'projectionGuarantee', 'template': 'issue'}},
        {'name': 'empty_predicate_list', 'edit': {'issue': {'projection': {'subject': iss['subject'], 'predicates': []}}},
         'error': {'case': 'projectionGuarantee', 'template': 'issue'}},
    ]

    def edited(edit):
        out = {t: dict(s) for t, s in specs.items()}
        for t, keys in edit.items():
            for name in (sorted(out) if t == '*' else [t]):
                for k, v in keys.items():
                    if v is None: out[name].pop(k, None)
                    else: out[name][k] = v
        return out

    # The lab guarantee agrees with every projection case it can judge (it has no `when` field check).
    for lc in lib_cases:
        e = lc['error']
        if e is None or e['case'] == 'projectionGuarantee':
            for t, keys in lc['edit'].items():
                p = keys.get('projection')
                if p and p['subject'] and p['predicates']:
                    assert bool(projection.guarantee(edited(lc['edit'])[t])) == (e is not None), lc['name']

    vec = {
        'description': (
            'Template projection conformance, contract 2.0.0 (C1 v2 shapes, C1b output shapes, C15 v2 projection over '
            'slots). The library is the 40 schema_version 2 templates in template_projection_v2_templates/ '
            '(the model lab\'s templates-v4, lab commit e3bca4d, copied byte for byte); every template but pattern has gold cases. Each case is a filled v4 template: '
            'gold cases are a gold v3 label converted by shapes.py to_v4, from '
            'KGF_RUNS/labelpipe/e4/*/*/grind/r2_extractor.jsonl first, then the other labelpipe runs, then '
            'KGF_RUNS/labels (each case\'s gold_source names its file). `expected` is projection.py project '
            'over the case fields, subject and object then normalised as CanonicalFactNormalizer.normalizedText / '
            'normalize_text do. Written by template_projection_v2.py. Both ports read this file.'),
        'version': 2,
        'templates_directory': 'template_projection_v2_templates',
        'library_digest': 'template-projection-v2',
        'cases': cases,
        'library_rule': (
            'A library is refused, first failure wins, in this order. (1) Schema version: definitions carrying more than '
            'one schema_version are mixedSchemaVersions (versions ascending); otherwise a version other than 2 is '
            'unsupportedSchemaVersion naming the first template by name. (2) Bits as template_bits_v1. (3) Shape, per '
            'template in name order: fields are exactly the shape\'s slots (factoid subject, value, qualifier; fact actor, '
            'action, object, when, where, outcome) in order, then `extras` in order (shapeFields); required_fields is '
            'exactly the shape\'s required set, factoid subject and value, fact action (shapeRequired); every `fixed` '
            'key, in key order, is a slot with a word that is not blank (fixedField); every `slot_map` key, in key order, '
            'is a slot that is not fixed, fed by a non-empty list (slotMap). (4) The projection block as C15: present '
            '(projectionMissing), every subject, object and when field a field (projectionField), every predicate in '
            'FactShapeCatalog (projectionPredicate), and the guarantee (projectionGuarantee). '
            'Each case applies `edit` to the 40-template library: template name (or * for every template) -> '
            'keys to replace, null removing the key.'),
        'library_cases': lib_cases,
    }
    (OUT / 'template_projection_v2.json').write_text(json.dumps(vec, indent=2, ensure_ascii=False) + '\n')
    print(len(cases), len(lib_cases))
