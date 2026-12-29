"""Writes kgf_finders_v2.json: the kgf-finders-v2 package rules (contract C4 v3), run by both ports.

A package holds the finder router's seed members, grouped into variants per finder, and the router
config (router_config.json, pinned by the manifest's router_config_sha256). The router's math is pinned
by kgf_router_parity_v2.json; this vector pins what a package must hold.

Run from this directory: python3 kgf_finders_v2.py
"""
import copy
import hashlib
import json

TEMPLATE_DIR = "template_projection_v2_templates"
GLICLASS_TOKENIZER = "gliclass_metaspace_tokenizer_v1.json"


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def router_text(router):
    """The router config's bytes, as written into the package."""
    return json.dumps(router, indent=1, sort_keys=True) + "\n"


def base_router():
    """A two-group router config: every (variant, template) cut byte 128 and an L table rising by one per byte."""
    groups = {}
    for group, templates, variants in [("fact", ["event", "purchase"], [("fact_gliclass_plain", "gliclass"), ("fact_arctic_plain", "arctic")]),
                                       ("factoid", ["age", "birthday"], [("factoid_gliclass_plain", "gliclass"), ("factoid_arctic_plain", "arctic")])]:
        ids = [v for v, _ in variants]
        groups[group] = {
            "variants": [{"id": v, "model": m, "recipe": "plain", "seed_runs": [f"runs/{v}/s42"]} for v, m in variants],
            "templates": templates,
            "trusted": {t: ids[0] for t in templates},
            "cut": {v: {t: {"p": 0.5, "byte": 128} for t in templates} for v in ids},
            "curves": {"K": 330, "KF": 330, "L_table": {v: {t: list(range(256)) for t in templates} for v in ids}},
        }
    return {"schema_version": 1, "threshold_mode": "bins", "ceiling": 10, "groups": groups}


def level_report(edits):
    """The report a valid case's package gives at the default levels: no map, or the fallbacks by kind."""
    texts = [e["value"] for e in edits if e["target"] == "level_map"]
    if not texts:
        return "no level map (every kind keeps its bins cut)"
    kinds = json.loads(texts[-1])["kinds"]
    fallbacks = [f"{k} 90 -> bins cut" for k in ["age", "birthday", "event", "purchase"] if "90" not in kinds.get(k, {})]
    return "fallback " + (", ".join(fallbacks) if fallbacks else "none")


def package_section():
    names = ["age", "birthday", "event", "purchase"]
    templates = {f"{n}.json": open(f"{TEMPLATE_DIR}/{n}.json").read() for n in names}
    files = {name: sha(text) for name, text in sorted(templates.items())}
    identity = "".join(f"{name}\t{digest}\n" for name, digest in sorted(files.items()))
    texts = {
        "age": "age: the stated age of a person in years",
        "birthday": "birthday: the date of a person's birthday",
        "event": "event: a completed personal event or experience",
        "purchase": "purchase: something bought, with buyer, price or seller",
    }
    router = base_router()
    with open(GLICLASS_TOKENIZER, encoding="utf-8", newline="") as source:
        tokenizer = source.read()
    untemplated = json.dumps(dict(json.loads(tokenizer), post_processor=None), indent=2, ensure_ascii=False) + "\n"
    manifest = {
        "schema_version": 3,
        "architecture": "kgf-finders-v2",
        "template_sha256": sha(identity),
        "template_files_sha256": files,
        "template_identity_format": "filename-tab-sha256-newline-v1",
        "router_config_sha256": sha(router_text(router)),
        "finders": {
            "factoid": {
                "labels": ["age", "birthday"],
                "label_texts": {k: texts[k] for k in ["age", "birthday"]},
                "variants": {"factoid_gliclass_plain": ["factoid_gliclass_plain_s42", "factoid_gliclass_plain_s43"],
                             "factoid_arctic_plain": ["factoid_arctic_plain_s42"]},
            },
            "fact": {
                "labels": ["event", "purchase"],
                "label_texts": {k: texts[k] for k in ["event", "purchase"]},
                "variants": {"fact_gliclass_plain": ["fact_gliclass_plain_s42"], "fact_arctic_plain": ["fact_arctic_plain_s42"]},
            },
        },
    }

    def gliclass(labels, length, t, class_token_pooling):
        return {"schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "<port>",
                "labels": labels, "max_labels": len(labels), "sequence_length": length, "temperature": t,
                "class_token_pooling": class_token_pooling}

    def arctic(labels, t):
        return {"schema_version": 1, "architecture": "arctic-finder-member-v1",
                "heads": {"categories": {"kind": "multilabel", "labels": labels}}, "head_hidden_size": 8, "temperature": t}

    # Every exported GLiClass member is trained with `average` pooling, so the members use it.
    # factoid_gliclass_plain_s42 is the one synthetic `first` member, kept so the pooling
    # section covers both modes.
    members = {
        "factoid_gliclass_plain_s42": gliclass(["age", "birthday"], 1088, 1.25, "first"),
        "factoid_gliclass_plain_s43": gliclass(["age", "birthday"], 1088, 1.0, "average"),
        "factoid_arctic_plain_s42": arctic(["birthday", "age"], 0.75),
        "fact_gliclass_plain_s42": gliclass(["event", "purchase"], 1152, 1.5, "average"),
        "fact_arctic_plain_s42": arctic(["purchase", "event"], 1.0),
    }

    def edit(target, path=None, value=None, delete=False):
        out = {"target": target}
        if path is not None:
            out["path"] = path
        if delete:
            out["delete"] = True
        else:
            out["value"] = value
        return out

    def routed(change):
        """Edits that replace router_config.json with the base router changed by `change`, and pin its sha256 in
        the manifest, so only the router's own rules can refuse it."""
        r = copy.deepcopy(router)
        change(r)
        text = router_text(r)
        return [edit("router", value=text), edit(m, ["router_config_sha256"], sha(text))]

    def set_in(path, value):
        def change(r):
            node = r
            for key in path[:-1]:
                node = node[key]
            node[path[-1]] = value
        return change

    def extra_template(r):
        g = r["groups"]["fact"]
        g["templates"] = ["event", "purchase", "zzz"]
        g["trusted"]["zzz"] = "fact_gliclass_plain"
        for v in ("fact_gliclass_plain", "fact_arctic_plain"):
            g["cut"][v]["zzz"] = {"p": 0.5, "byte": 128}
            g["curves"]["L_table"][v]["zzz"] = list(range(256))

    def template_in_two_groups(r):
        g = r["groups"]["fact"]
        g["templates"] = ["age", "event", "purchase"]
        g["trusted"]["age"] = "fact_gliclass_plain"
        for v in ("fact_gliclass_plain", "fact_arctic_plain"):
            g["cut"][v]["age"] = {"p": 0.5, "byte": 128}
            g["curves"]["L_table"][v]["age"] = list(range(256))

    def rename_variant(r):
        g = r["groups"]["fact"]
        g["variants"][1]["id"] = "Fact_arctic_plain"
        for table in (g["cut"], g["curves"]["L_table"]):
            table["Fact_arctic_plain"] = table.pop("fact_arctic_plain")

    def raw_router(text):
        return [edit("router", value=text), edit(m, ["router_config_sha256"], sha(text))]

    def level_map_text(kinds):
        return json.dumps({"schema_version": 1, "kinds": kinds}, indent=1, sort_keys=True) + "\n"

    age_rule = {"strong": "factoid_arctic_plain", "tA": 140, "bA": 100, "tB": {"factoid_gliclass_plain": 130}}

    def mapped(kinds):
        """Edits that write level-map.json with `kinds` and pin it in the manifest."""
        text = level_map_text(kinds)
        return [edit("level_map", value=text), edit(m, ["level_map_sha256"], sha(text))]

    def decreasing(r):
        r["groups"]["fact"]["curves"]["L_table"]["fact_arctic_plain"]["event"] = list(range(255, -1, -1))

    m = "manifest"
    r = "router"
    cases = [
        ("valid", [], None),
        # Top-level manifest.
        ("schema_version_2", [edit(m, ["schema_version"], 2)], "invalid finder package manifest"),
        ("finders_v1_architecture", [edit(m, ["architecture"], "kgf-finders-v1")], "invalid finder package manifest"),
        ("diagnostic_only", [edit(m, ["diagnostic_only"], True)], "invalid finder package manifest"),
        ("a_third_finder", [edit(m, ["finders", "other"], copy.deepcopy(manifest["finders"]["fact"]))], "invalid finder package manifest"),
        ("fact_finder_absent", [edit(m, ["finders", "fact"], delete=True)], "invalid finder package manifest"),
        ("router_sha_absent", [edit(m, ["router_config_sha256"], delete=True)], "invalid finder package manifest"),
        # The router config: present, pinned, valid, over exactly the two finders and their labels.
        ("router_absent", [edit(r, delete=True)], "invalid finder router"),
        ("router_sha_differs", [edit(m, ["router_config_sha256"], "0" * 64)], "invalid finder router"),
        ("router_schema_2", routed(set_in(["schema_version"], 2)), "invalid finder router"),
        ("router_mode_unknown", routed(set_in(["threshold_mode"], "learned")), "invalid finder router"),
        ("router_mode_absent_is_bins", routed(lambda x: x.pop("threshold_mode")), None),
        ("router_ceiling_zero", routed(set_in(["ceiling"], 0)), "invalid finder router"),
        ("router_one_group", routed(lambda x: x["groups"].pop("factoid")), "invalid finder router"),
        ("router_cut_byte_256", routed(set_in(["groups", "fact", "cut", "fact_arctic_plain", "event", "byte"], 256)), "invalid finder router"),
        ("router_trusts_an_unknown_variant", routed(set_in(["groups", "fact", "trusted", "event"], "fact_gliclass_soft")), "invalid finder router"),
        ("router_curve_table_decreasing", routed(decreasing), "invalid finder router"),
        ("router_curve_table_short", routed(set_in(["groups", "fact", "curves", "L_table", "fact_arctic_plain", "event"], list(range(255)))), "invalid finder router"),
        ("router_unknown_model", routed(set_in(["groups", "fact", "variants", 1, "model"], "judge")), "invalid finder router"),
        ("router_templates_differ_from_labels", routed(extra_template), "invalid finder router"),
        ("router_ceiling_1e16", routed(set_in(["ceiling"], 10 ** 16)), "invalid finder router"),
        ("router_variant_id_uppercase", routed(rename_variant), "invalid finder router"),
        # A template in two groups (ruling R4 A): FactRouterConfig refuses it, before the labels check would.
        ("router_template_in_two_groups", routed(template_in_two_groups), "invalid finder router"),
        # The level map: present exactly when pinned, matching its pin, valid, naming only the router's kinds and
        # finder variants (the Jev judge is never a finder).
        ("level_map_pinned", mapped({"age": {"90": age_rule}}), None),
        ("level_map_unpinned", [edit("level_map", value=level_map_text({"age": {"90": age_rule}}))], "invalid finder level map"),
        ("level_map_pinned_but_absent", [edit(m, ["level_map_sha256"], sha(level_map_text({})))], "invalid finder level map"),
        ("level_map_sha_differs", mapped({"age": {"90": age_rule}})[:1] + [edit(m, ["level_map_sha256"], "0" * 64)],
         "invalid finder level map"),
        ("level_map_band_above_accept", mapped({"age": {"90": dict(age_rule, bA=141)}}), "invalid finder level map"),
        # An empty tB is "A alone" (ruling R3 A), written with bA equal to tA; with a backup band it is refused.
        ("level_map_a_alone", mapped({"age": {"90": dict(age_rule, bA=140, tB={})}}), None),
        ("level_map_a_alone_with_a_band", mapped({"age": {"90": dict(age_rule, tB={})}}), "invalid finder level map"),
        ("level_map_kind_outside_router", mapped({"zzz": {"90": age_rule}}), "invalid finder level map"),
        ("level_map_variant_of_the_other_finder", mapped({"age": {"90": dict(age_rule, strong="fact_arctic_plain")}}),
         "invalid finder level map"),
        ("level_map_names_the_jev_judge", mapped({"age": {"90": dict(age_rule, tB={"jev": 130})}}), "invalid finder level map"),
        # A key repeated in an object: Foundation would keep the first value and serde_json the last.
        ("router_repeats_a_key", raw_router(router_text(router).replace('"ceiling": 10,', '"ceiling": 10,\n "ceiling": 1,')),
         "invalid finder router"),
        ("manifest_repeats_a_key", [edit("manifest_text", value=json.dumps(manifest).replace('"schema_version": 3,', '"schema_version": 3, "schema_version": 3,'))],
         "invalid finder package manifest"),
        # Repeated inside a map: serde_json would keep the last entry where Foundation keeps the first.
        ("manifest_variants_repeat_a_key", [edit("manifest_text", value=json.dumps(manifest).replace(
            '"fact_arctic_plain": ["fact_arctic_plain_s42"]',
            '"fact_arctic_plain": ["fact_arctic_plain_s42"], "fact_arctic_plain": ["fact_arctic_plain_s42"]'))],
         "invalid finder package manifest"),
        # Labels are exactly the templates of the finder's shape.
        ("factoid_labels_miss_a_factoid", [edit(m, ["finders", "factoid", "labels"], ["age"]),
                                           edit(m, ["finders", "factoid", "label_texts"], {"age": texts["age"]})],
         "finder labels differ from templates"),
        ("labels_not_in_canonical_order", [edit(m, ["finders", "fact", "labels"], ["purchase", "event"])], "invalid finder labels"),
        ("label_texts_miss_a_label", [edit(m, ["finders", "fact", "label_texts", "purchase"], delete=True)], "invalid finder labels"),
        ("label_text_empty", [edit(m, ["finders", "fact", "label_texts", "purchase"], "")], "invalid finder labels"),
        ("label_text_reserved_marker", [edit(m, ["finders", "fact", "label_texts", "purchase"], "purchase: <<SEP>>")], "invalid finder labels"),
        # Variants and their seed directories.
        ("a_router_variant_without_members", [edit(m, ["finders", "fact", "variants", "fact_arctic_plain"], delete=True)], "invalid finder members"),
        ("a_variant_the_router_lacks", [edit(m, ["finders", "fact", "variants", "fact_gliclass_soft"], ["fact_gliclass_soft_s42"])], "invalid finder members"),
        ("a_variant_without_seeds", [edit(m, ["finders", "fact", "variants", "fact_arctic_plain"], [])], "invalid finder members"),
        ("member_directory_escapes", [edit(m, ["finders", "fact", "variants", "fact_gliclass_plain"], ["../fact_gliclass_plain_s42"])], "invalid finder members"),
        ("member_directory_repeats", [edit(m, ["finders", "fact", "variants", "fact_arctic_plain"], ["fact_gliclass_plain_s42"])], "invalid finder members"),
        # Seed directories are lowercase ids: on a case-insensitive volume these two would be one directory.
        ("member_directory_uppercase", [edit(m, ["finders", "fact", "variants", "fact_arctic_plain"], ["FACT_GLICLASS_PLAIN_S42"])], "invalid finder members"),
        ("member_directory_absent", [edit("member_dir:fact_gliclass_plain_s42", delete=True)], "invalid GLiClass finder member"),
        # A seed member is the kind its variant's model names.
        ("an_arctic_member_under_a_gliclass_variant", [edit(m, ["finders", "fact", "variants", "fact_gliclass_plain"], ["fact_arctic_plain_s42"]),
                                                       edit(m, ["finders", "fact", "variants", "fact_arctic_plain"], ["fact_gliclass_plain_s42"])],
         "invalid GLiClass finder member"),
        # GLiClass member.
        ("gliclass_schema_version_1", [edit("member:fact_gliclass_plain_s42", ["schema_version"], 1)], "invalid GLiClass finder member"),
        ("gliclass_pooling_absent", [edit("member:fact_gliclass_plain_s42", ["class_token_pooling"], delete=True)], "invalid GLiClass finder member"),
        ("gliclass_pooling_unknown", [edit("member:fact_gliclass_plain_s42", ["class_token_pooling"], "max")], "invalid GLiClass finder member"),
        ("gliclass_pooling_capitalised", [edit("member:fact_gliclass_plain_s42", ["class_token_pooling"], "First")], "invalid GLiClass finder member"),
        ("gliclass_pooling_object_first", [edit("member:fact_gliclass_plain_s42", ["class_token_pooling"], {"first": None})], "invalid GLiClass finder member"),
        ("gliclass_pooling_object_empty", [edit("member:fact_gliclass_plain_s42", ["class_token_pooling"], {})], "invalid GLiClass finder member"),
        ("gliclass_max_labels_differs", [edit("member:fact_gliclass_plain_s42", ["max_labels"], 3)], "invalid GLiClass finder member"),
        ("gliclass_labels_differ", [edit("member:fact_gliclass_plain_s42", ["labels"], ["purchase", "event"])], "invalid GLiClass finder member"),
        ("gliclass_other_runtime", [edit("member:fact_gliclass_plain_s42", ["runtime"], "gliclass-onnx")], "invalid GLiClass finder member"),
        ("gliclass_second_seed_temperature_zero", [edit("member:factoid_gliclass_plain_s43", ["temperature"], 0.0)], "invalid GLiClass finder member"),
        ("gliclass_tokenizer_absent", [edit("gliclass_member_file:fact_gliclass_plain_s42/tokenizer.json", delete=True)],
         "invalid GLiClass finder member"),
        ("gliclass_tokenizer_without_template", [edit("gliclass_member_file:fact_gliclass_plain_s42/tokenizer.json", value=untemplated)],
         "invalid GLiClass finder member"),
        ("label_text_holds_open_boundary_token", [edit(m, ["finders", "fact", "label_texts", "event"], "an <bos> event")],
         "invalid finder labels"),
        ("label_text_holds_close_boundary_token", [edit(m, ["finders", "fact", "label_texts", "event"], "an <eos> event")],
         "invalid finder labels"),
        # Arctic member: one multilabel categories head holding the finder's labels, no variant heads.
        ("arctic_labels_differ", [edit("member:factoid_arctic_plain_s42", ["heads", "categories", "labels"], ["age"])], "invalid Arctic finder member"),
        ("arctic_variant_head", [edit("member:factoid_arctic_plain_s42", ["heads", "variant__age"], {"kind": "multilabel", "labels": ["x"]})], "invalid Arctic finder member"),
        ("arctic_head_hidden_size_zero", [edit("member:factoid_arctic_plain_s42", ["head_hidden_size"], 0)], "invalid Arctic finder member"),
        # Schema 2 lists graph sizes; schema 1 ignores the new key.
        ("arctic_schema2_512", [edit("member:fact_arctic_plain_s42", ["schema_version"], 2), edit("member:fact_arctic_plain_s42", ["sequence_lengths"], [512])], None),
        ("arctic_schema2_two_sizes", [edit("member:fact_arctic_plain_s42", ["schema_version"], 2), edit("member:fact_arctic_plain_s42", ["sequence_lengths"], [512, 2048])], None),
        ("arctic_schema2_missing", [edit("member:fact_arctic_plain_s42", ["schema_version"], 2)], "invalid Arctic finder member"),
        *[(name, [edit("member:fact_arctic_plain_s42", ["schema_version"], 2), edit("member:fact_arctic_plain_s42", ["sequence_lengths"], sizes)], "invalid Arctic finder member") for name, sizes in [
            ("arctic_schema2_empty", []), ("arctic_schema2_decreasing", [512, 64]),
            ("arctic_schema2_duplicate", [512, 512]), ("arctic_schema2_too_small", [2, 512]),
            ("arctic_schema2_integral_float", [512.0]), ("arctic_schema2_fraction", [512.5]),
            ("arctic_schema2_not_array", "512")]],
        ("arctic_schema1_ignores_sizes", [edit("member:fact_arctic_plain_s42", ["sequence_lengths"], [2048])], None),
        ("arctic_schema3", [edit("member:fact_arctic_plain_s42", ["schema_version"], 3)], "invalid Arctic finder member"),
        *[(name, [edit(m, ["span_budget"], value)], error) for name, value, error in [
            ("span_budget_300", 300, None), ("span_budget_integral_float", 510.0, None),
            ("span_budget_zero", 0, "invalid finder package manifest"),
            ("span_budget_511", 511, "invalid Arctic finder member"),
            ("span_budget_2047", 2047, "invalid finder package manifest"),
            ("span_budget_string", "510", "invalid finder package manifest"),
            ("span_budget_fraction", 510.5, "invalid finder package manifest")]],
        ("span_budget_2046", [edit(m, ["span_budget"], 2046),
                              edit("member:fact_arctic_plain_s42", ["schema_version"], 2),
                              edit("member:fact_arctic_plain_s42", ["sequence_lengths"], [512, 2048]),
                              edit("member:factoid_arctic_plain_s42", ["schema_version"], 2),
                              edit("member:factoid_arctic_plain_s42", ["sequence_lengths"], [512, 2048])], None),
        *[(name, [edit(m, ["span_budget"], 100), edit("member:fact_arctic_plain_s42", ["schema_version"], 2),
                   edit("member:fact_arctic_plain_s42", ["sequence_lengths"], [length])], error)
          for name, length, error in [("arctic_budget_64", 64, "invalid Arctic finder member"),
                                      ("arctic_budget_boundary", 102, None),
                                      ("arctic_budget_below_boundary", 101, "invalid Arctic finder member")]],
        # Integer fields read as Swift reads an Int: an integral number written with a fraction is an integer,
        # a non-integral one refuses the manifest.
        ("integers_written_as_integral_floats", [edit(m, ["schema_version"], 3.0),
                                                 edit("member:fact_gliclass_plain_s42", ["max_labels"], 2.0),
                                                 edit("member:fact_gliclass_plain_s42", ["sequence_length"], 1152.0),
                                                 edit("member:factoid_arctic_plain_s42", ["head_hidden_size"], 8.0)], None),
        ("gliclass_max_labels_non_integral", [edit("member:fact_gliclass_plain_s42", ["max_labels"], 2.5)], "invalid GLiClass finder member"),
        # Templates keep the 1a identity rule.
        ("template_bytes_changed", [edit("template:age.json", value=templates["age.json"].replace("Demographics", "Demography"))], "selector template"),
    ]
    return {
        "templates": templates,
        "vocab": "[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n",
        "manifest": manifest,
        "router": router_text(router),
        "members": members,
        "gliclass_member_files": {"tokenizer.json": tokenizer},
        "rule": "the base package writes each of `members` as `<dir>/member_manifest.json`, and into each member "
                "whose `architecture` is `gliclass-finder-member-v1` every file of `gliclass_member_files` "
                "(file name -> text). "
                "edits apply in order to the base package: `manifest` or `member:<dir>` set (or delete) the value "
                "at `path`; `manifest_text` writes `value` as selector_manifest.json's text in place of the "
                "manifest; `router` replaces router_config.json's text with `value` (or deletes the file); "
                "`level_map` writes level-map.json's text (the base package has none); "
                "`member_dir:<dir>` with `delete` removes that member directory; "
                "`gliclass_member_file:<dir>/<file>` replaces that member file's text with `value` (or, with "
                "`delete`, leaves the file out); `template:<file>` replaces the "
                "file's text. `<port>` is the loading port's GLiClass runtime. A refused package names the "
                "family in `error` in its reason; a valid one routes in the mode `mode` names, and its quality "
                "level report at the default levels is `level_report`.",
        "cases": [dict({"name": name, "edits": edits},
                       **({"valid": True, "mode": "bins", "level_report": level_report(edits),
                           "span_budget": int(next((e["value"] for e in edits if e["target"] == "manifest" and e.get("path") == ["span_budget"]), 510))} if error is None
                          else {"valid": False, "error": error}))
                  for name, edits, error in cases],
    }


def pooling_section(members):
    """Exact dyadic pooling, hidden-state reductions and dot products for both member modes."""
    # Synthetic ids: [CLS]=1, <<LABEL>>=2, <<SEP>>=3, [SEP]=4.
    # As GliclassPrompt.window does, the final span includes everything through [SEP].
    hidden = [[v / 8 for v in row] for row in [
        [16, -16, 8, -8],
        [8, -4, 2, 6],
        [-8, 12, 6, -2],
        [4, 8, -8, 2],
        [12, -4, 16, -6],
        [-4, 16, 0, 8],
        [16, -8, -4, 12],
    ]]
    text = [v / 8 for v in [4, -8, 12, 2]]
    windows = [
        ("two_and_four_token_spans",
         {"ids": [1, 2, 10, 2, 11, 3, 4], "label_spans": [[1, 3], [3, 7]], "separator": 5}, hidden),
        ("one_and_four_token_spans",
         {"ids": [1, 2, 2, 11, 3, 4], "label_spans": [[1, 2], [2, 6]], "separator": 4}, hidden[:2] + hidden[3:]),
    ]
    cases = []
    for name, window, states in windows:
        for member in ("factoid_gliclass_plain_s42", "factoid_gliclass_plain_s43"):
            mode = members[member]["class_token_pooling"]
            pool = []
            for start, end in window["label_spans"]:
                row = [0.0] * len(window["ids"])
                if mode == "first":
                    row[start] = 1.0
                elif mode == "average":
                    row[start:end] = [1.0 / (end - start)] * (end - start)
                else:
                    raise ValueError(f"unknown class_token_pooling: {mode}")
                pool.append(row)
            pooled = [[sum(weight * state[h] for weight, state in zip(row, states))
                       for h in range(len(text))] for row in pool]
            scores = [sum(value * feature for value, feature in zip(row, text)) for row in pooled]
            cases.append({"name": f"{mode}_{name}", "member": member, "window": window,
                          "hidden": states, "text": text,
                          "expected": {"class_token_pooling": mode, "pool": pool, "pooled": pooled, "scores": scores}})
    return {"cases": cases}


def main():
    package = package_section()
    vector = {"schema": "kgf_finders_v2", "package": package, "pooling": pooling_section(package["members"])}
    with open("kgf_finders_v2.json", "w") as out:
        json.dump(vector, out, indent=2, ensure_ascii=False)
        out.write("\n")


if __name__ == "__main__":
    main()
