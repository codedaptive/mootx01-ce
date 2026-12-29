"""Writes the finder level map's shared files (a quality level per kind), read by both ports.

- kgf_level_map_placeholder.json: the placeholder level-map.json a finder package ships, which maps
  every kind to the rule its bins cut already applies. At level 90 every kind's rule is the bins cut:
  the strong variant is the
  kind's trusted variant with tA its cut byte, bA 0, and every alternative weak at its cut byte. So the
  default level routes exactly as the bins cut does (kgf_router_parity_v2.json). Other levels are
  absent: a stricter level falls back to 90, a looser one to the bins cut, which is the same rule.
- kgf_level_map_v1.json: the conformance vector. `map_text` is one valid map (an A-alone rule included) over
  kgf_router_config_v2.json; `malformed` are texts every port refuses; `resolutions` pin the level
  fallback (the asked level, else the next looser one with a rule, else the bins cut); `edges` pin the
  accept rule at the edges of tA, bA and tB.

The rule, per kind at the chosen level, on score bytes (FactSignalQuant): accept when A >= tA, or when
A >= bA and some weak variant's B >= tB[variant]. An empty tB is "A alone" and must have bA equal to tA
and then accepts at A >= tA only. Bins as the cut's: 1 = A >= tA and a weak variant
passes, 2 = A >= tA alone (both ordered by A), 3 = bA <= A < tA with a weak variant passing (ordered by
the best B - tB).

Run from this directory: python3 kgf_level_map_v1.py
"""
import json

LEVELS = [95, 90, 85, 80, 75]
DEFAULT = 90


def text(value):
    return json.dumps(value, indent=1, sort_keys=True) + "\n"


def placeholder(config):
    kinds = {}
    for group in config["groups"].values():
        ids = [v["id"] for v in group["variants"]]
        for template in group["templates"]:
            strong = group["trusted"][template]
            kinds[template] = {"90": {
                "strong": strong,
                "tA": group["cut"][strong][template]["byte"],
                "bA": 0,
                "tB": {v: group["cut"][v][template]["byte"] for v in ids if v != strong},
            }}
    return {"schema_version": 1, "kinds": kinds,
            "provenance": "placeholder: at level 90 every kind is the router config's bins cut "
                          "(kgf_router_config_v2.json); project 2 ships the real table"}


def resolve(kinds, levels, templates):
    """Kind -> the level applied (None = bins cut) and the fallback text, as both ports resolve."""
    applied, fallbacks = {}, []
    for template in sorted(templates):
        asked = levels.get(template, DEFAULT)
        if asked not in LEVELS:
            asked = DEFAULT
        found = next((level for level in LEVELS[LEVELS.index(asked):] if str(level) in kinds.get(template, {})), None)
        applied[template] = found
        if found != asked:
            fallbacks.append(f"{template} {asked} -> " + (str(found) if found is not None else "bins cut"))
    return applied, ", ".join(fallbacks) if fallbacks else "none"


def route_bin(rule, bytes_):
    a = bytes_.get(rule["strong"], 0)
    margins = [bytes_.get(v, 0) - t for v, t in rule["tB"].items() if bytes_.get(v, 0) >= t]
    if a >= rule["tA"]:
        return [2 if not margins else 1, a]
    if a >= rule["bA"] and margins:
        return [3, max(margins)]
    return None


def main():
    config = json.load(open("kgf_router_config_v2.json"))
    with open("kgf_level_map_placeholder.json", "w") as f:
        f.write(text(placeholder(config)))

    templates = [t for g in config["groups"].values() for t in g["templates"]]
    rule = lambda strong, tA, bA, tB: {"strong": strong, "tA": tA, "bA": bA, "tB": tB}
    kinds = {
        # A strong variant other than the config's trusted one (factoid_gliclass_soft), two levels.
        "age": {"90": rule("factoid_arctic_soft", 150, 100, {"factoid_gliclass_soft": 120}),
                "80": rule("factoid_arctic_soft", 130, 90, {"factoid_gliclass_soft": 110, "factoid_arctic_plain": 100})},
        # Only the strictest level: every looser level keeps the bins cut.
        "event": {"95": rule("fact_arctic_plain", 200, 180, {"fact_gliclass_plain": 190})},
        # Listed with no level: unmapped.
        "identifier": {},
        # A one-model rule: an empty tB means "A alone", written with bA equal to tA (no backup band).
        "residence": {"90": rule("factoid_arctic_plain", 160, 160, {})},
    }
    map_value = {"schema_version": 1, "kinds": kinds, "provenance": {"source": "conformance vector"}}
    valid_rule = '{"strong":"factoid_arctic_soft","tA":150,"bA":100,"tB":{"factoid_gliclass_soft":120}}'

    def one(rule_text, extra=""):
        return '{"schema_version":1,"kinds":{"age":{"90":' + rule_text + '}}' + extra + '}'

    malformed = [
        ("schema version 2", '{"schema_version":2,"kinds":{}}'),
        ("no kinds", '{"schema_version":1}'),
        ("an unknown top-level key", '{"schema_version":1,"kinds":{},"levels":{}}'),
        ("a level not offered", one(valid_rule).replace('"90"', '"70"')),
        ("a level written with a leading zero", one(valid_rule).replace('"90"', '"090"')),
        ("bA above tA", one(valid_rule.replace('"bA":100', '"bA":151'))),
        ("tA past 255", one(valid_rule.replace('"tA":150', '"tA":256'))),
        ("a negative tB", one(valid_rule.replace('"factoid_gliclass_soft":120', '"factoid_gliclass_soft":-1'))),
        ("a fractional tA", one(valid_rule.replace('"tA":150', '"tA":150.5'))),
        ("a boolean tA", one(valid_rule.replace('"tA":150', '"tA":true'))),
        ("a string level value", one(valid_rule.replace('"tA":150', '"tA":"150"'))),
        ("no weak variant with bA below tA", one(valid_rule.replace('{"factoid_gliclass_soft":120}', '{}'))),
        ("the strong variant named weak", one(valid_rule.replace('"factoid_gliclass_soft":120', '"factoid_arctic_soft":120'))),
        ("an unknown rule key", one(valid_rule.replace('"bA":100', '"bA":100,"tC":1'))),
        ("a missing rule key", one(valid_rule.replace('"bA":100,', ''))),
        ("a kind that is not an id", one(valid_rule).replace('"age"', '"Age"')),
        ("a repeated key", one(valid_rule.replace('"tA":150', '"tA":150,"tA":151'))),
        ("a trailing comma", one(valid_rule).replace('}}}', '}},}')),
    ]
    # A byte-order mark is a property of the file's bytes, which a JSON string cannot carry through every parser
    # (Foundation drops it from a decoded string), so each port's test prefixes it to map_text itself.
    # Well formed and schema-valid, refused against kgf_router_config_v2.json at the package load.
    against_router = [
        ("a kind outside the router", one(valid_rule).replace('"age"', '"not_a_kind"')),
        ("a strong variant of another group", one(valid_rule.replace('"strong":"factoid_arctic_soft"', '"strong":"fact_arctic_soft"'))),
        ("the Jev judge named as a finder", one(valid_rule.replace('"strong":"factoid_arctic_soft"', '"strong":"jev"'))),
        ("the Jev judge named as a weak finder", one(valid_rule.replace('"factoid_gliclass_soft":120', '"jev":120'))),
    ]
    resolutions = []
    for levels in [{}, {"age": 95}, {"age": 85}, {"age": 80}, {"age": 75}, {"event": 95}, {"event": 90}, {"age": 70}]:
        applied, fallback = resolve(kinds, levels, templates)
        resolutions.append({"levels": levels, "applied": {k: applied[k] for k in ["age", "event", "identifier", "name_link", "residence"]},
                            "fallback_text": fallback})
    edge_rule = kinds["age"]["90"]
    two_weak = kinds["age"]["80"]
    a_alone = kinds["residence"]["90"]
    edges = []
    for name, r, b, kind in [(*row, "age") for row in [
        ("A at tA, no weak: bin 2", edge_rule, {"factoid_arctic_soft": 150}),
        ("A one below tA, no weak: refused", edge_rule, {"factoid_arctic_soft": 149}),
        ("A at tA, weak at tB: bin 1", edge_rule, {"factoid_arctic_soft": 150, "factoid_gliclass_soft": 120}),
        ("A in the band, weak at tB: bin 3, margin 0", edge_rule, {"factoid_arctic_soft": 149, "factoid_gliclass_soft": 120}),
        ("A in the band, weak above tB: bin 3, margin 5", edge_rule, {"factoid_arctic_soft": 149, "factoid_gliclass_soft": 125}),
        ("A at bA, weak at tB: bin 3", edge_rule, {"factoid_arctic_soft": 100, "factoid_gliclass_soft": 120}),
        ("A one below bA, weak at 255: refused", edge_rule, {"factoid_arctic_soft": 99, "factoid_gliclass_soft": 255}),
        ("A in the band, weak one below tB: refused", edge_rule, {"factoid_arctic_soft": 149, "factoid_gliclass_soft": 119}),
        ("A in the band, a variant the rule does not name passes: refused", edge_rule,
         {"factoid_arctic_soft": 149, "factoid_gliclass_plain": 255, "factoid_arctic_plain": 255}),
        ("the config's trusted variant (weak here) at 255, A below bA: refused", edge_rule, {"factoid_gliclass_soft": 255}),
        ("two weak variants: the best margin", two_weak, {"factoid_arctic_soft": 95, "factoid_gliclass_soft": 112, "factoid_arctic_plain": 108}),
        ("two weak variants, A at tA: bin 1 by A", two_weak, {"factoid_arctic_soft": 130, "factoid_arctic_plain": 100}),
    ]] + [
        ("A alone at tA: bin 2", a_alone, {"factoid_arctic_plain": 160}, "residence"),
        ("A alone above tA, every other variant at 255: bin 2 by A", a_alone,
         {"factoid_arctic_plain": 200, "factoid_gliclass_plain": 255, "factoid_gliclass_soft": 255, "factoid_arctic_soft": 255},
         "residence"),
        ("A alone one below tA, every other variant at 255: refused", a_alone,
         {"factoid_arctic_plain": 159, "factoid_gliclass_plain": 255, "factoid_gliclass_soft": 255, "factoid_arctic_soft": 255},
         "residence"),
    ]:
        edges.append({"name": name, "kind": kind, "group": "factoid", "rule": r, "bytes": b, "expected": route_bin(r, b)})
    vector = {
        "about":
            "Finder level map conformance (a quality level per fact kind), over kgf_router_config_v2.json. "
            "map_text parses; every malformed text is refused as 'invalid finder level map'; every against_router "
            "text parses and is refused when checked against the router config; resolutions pin the fallback for the "
            "listed kinds (applied null = bins cut) and the whole fallback text; edges pin [bin, sort] or null for "
            "one candidate in bins mode, every unnamed variant scoring 0.",
        "version": 1,
        "router_config": "kgf_router_config_v2.json",
        "map_text": text(map_value),
        "map": kinds,
        "malformed": [{"why": w, "text": t} for w, t in malformed],
        "against_router": [{"why": w, "text": t} for w, t in against_router],
        "resolutions": resolutions,
        "edges": edges,
    }
    with open("kgf_level_map_v1.json", "w") as f:
        f.write(text(vector))


if __name__ == "__main__":
    main()
