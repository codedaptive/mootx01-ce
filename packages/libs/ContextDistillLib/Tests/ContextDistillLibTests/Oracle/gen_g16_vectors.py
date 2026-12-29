#!/usr/bin/env python3
# Generate G-16 Unicode parity vectors from the frozen Python oracles.
# Calls distill_plus_converter.project_intent_trailer, split_enrichment,
# estimate_tokens, _known_speaker, _speaker_turns, _intent_atoms, _normalized_atom_text,
# _normalized_terms, _source_occurrences, render_peer_attributed_prose and
# REVISION_MARKER_RE and the digit-bearing intent scanner regexes, plus
# record_shape_classifier.classify_record.
# Unicode tables use Python str operations and CPython's regex folding data;
# learned-compression whitespace probes use str semantics, not an oracle.
# Re-run with python3 -I <path>/gen_g16_vectors.py; --write-regex-tables also
# regenerates the frozen regex-class tables used by the Swift and Rust ports.

from __future__ import annotations

import argparse
from collections import defaultdict
from dataclasses import asdict
from itertools import combinations
import json
from pathlib import Path
import re
import sys
import unicodedata

# Explicitly locate the frozen siblings under isolated Python as well. Do not
# leave bytecode files next to the read-only oracle when generating vectors.
sys.dont_write_bytecode = True
ORACLE_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(ORACLE_DIR))
import distill_plus_converter as dpc
import record_shape_classifier as rsc


SEPARATORS = (
    ("u001c", "\u001c"),
    ("u001d", "\u001d"),
    ("u001e", "\u001e"),
    ("u001f", "\u001f"),
    ("u2028", " "),
    ("u0085", "\u0085"),
    ("u2029", " "),
    ("crlf", "\r\n"),
    ("cr", "\r"),
)
CASE_CHARACTERS = (
    ("sharp_s", "ß"),
    ("long_s", "ſ"),
    ("dotless_i", "ı"),
    ("dotted_i", "İ"),
    ("kelvin", "K"),
    ("fi_ligature", "ﬁ"),
)
# Leftmost-start inputs. TRAILER_RE.search takes the first valid "(*[" candidate
# (whitespace run, then "(*[", then whitespace) and runs to the end of the string.
# The two-candidate, interior-newline and multi-whitespace inputs hold two valid
# candidates; a port that takes the rightmost candidate gives a different start,
# body and trailer on them. The one-candidate control and the two invalid-first
# inputs hold exactly one valid trailer, so leftmost and rightmost readings agree.
# Expectations come from the oracle at generation time, never by hand.
TRAILER_LEFTMOST_INPUTS = (
    ("trailer_leftmost_two_candidates", "a (*[ x ]*) (*[ y ]*)"),
    ("trailer_leftmost_one_candidate_control", "a (*[ x ]*)"),
    ("trailer_leftmost_invalid_first_no_ws", "a(*[ x ]*) (*[ y ]*)"),
    ("trailer_leftmost_invalid_first_no_interior_ws", "a (*[x ]*) (*[ y ]*)"),
    ("trailer_leftmost_interior_newline", "a (*[ x\nz ]*) (*[ y ]*)"),
    ("trailer_leftmost_multi_ws_trailing_ws", "a \t  (*[ x ]*) (*[ y ]*) \n"),
)
OFFSET_UNITS = "Unicode code points; zero-based, half-open spans"
IGNORECASE_METHOD = (
    "CPython _sre.unicode_tolower + re._casefix._EXTRA_CASES connected "
    "components over all non-surrogate code points with str case mappings; "
    "each unordered pair verified with re.fullmatch(re.escape(left), right, "
    "re.IGNORECASE) in both directions; equal str.lower() pairs excluded"
)


def case(name: str, inputs: str | dict, expected, **notes) -> dict:
    """Give every section the same name/input/expected envelope."""
    return {"name": name, "input": inputs, "expected": expected, **notes}


def projection(source: str, trailer: str) -> dict:
    """Serialize the oracle's return tuple without reimplementing projection."""
    projected, details = dpc.project_intent_trailer(source, trailer)
    return {"projected_trailer": projected, "details": details}


def trailer_case(name: str, source: str, trailer: str) -> dict:
    return case(name, {"source": source, "trailer": trailer},
                projection(source, trailer))


def speaker_case(name: str, text: str) -> dict:
    parsed = dpc._known_speaker(text)
    expected = None if parsed is None else {
        "speaker": parsed[0], "body_start": parsed[1],
    }
    return case(name, text, expected, offset_units=OFFSET_UNITS)


def turns_case(name: str, text: str) -> dict:
    return case(name, text, [asdict(turn) for turn in dpc._speaker_turns(text)],
                offset_units=OFFSET_UNITS)


def intent_atoms_case(name: str, text: str) -> dict:
    """Pin exact atoms, including answer kinds, through the shipping entry point."""
    atoms, _, _, _, _ = dpc._intent_atoms(text)
    return case(name, text, [asdict(atom) for atom in atoms],
                offset_units=OFFSET_UNITS)


def atom_case(name: str, text: str, kind: str) -> dict:
    atom = dpc.IntentAtom(atom_id=0, start=0, end=len(text), text=text, kind=kind)
    return case(name, {"text": text, "kind": kind},
                dpc._normalized_atom_text(atom))


def occurrences_case(name: str, source: str, value: str) -> dict:
    expected = [{"start": match.start(), "end": match.end(),
                 "text": match.group(0)}
                for match in dpc._source_occurrences(source, value)]
    return case(name, {"source": source, "value": value}, expected,
                offset_units=OFFSET_UNITS)


def revision_case(name: str, text: str) -> dict:
    match = dpc.REVISION_MARKER_RE.search(text)
    return case(name, text, {
        "matched": match is not None,
        "span": list(match.span()) if match is not None else None,
        "text": match.group(0) if match is not None else None,
    }, offset_units=OFFSET_UNITS)


def scanner_case(name: str, pattern: str, text: str) -> dict:
    """Read spans and captures directly from the oracle's compiled regex."""
    regex = getattr(dpc, pattern)
    expected = [{"start": match.start(), "end": match.end(),
                 "text": match.group(0), "groups": list(match.groups())}
                for match in regex.finditer(text)]
    return case(name, {"pattern": pattern, "text": text}, expected,
                offset_units=OFFSET_UNITS)


def whitespace_case(name: str, text: str) -> dict:
    # There is no learned-compression Python oracle. Maximal runs and trimming
    # here intentionally specify only Python str.isspace()/str.strip().
    spans = []
    start = None
    for index, char in enumerate(text):
        if char.isspace():
            if start is not None:
                spans.append({"start": start, "end": index,
                              "text": text[start:index]})
                start = None
        elif start is None:
            start = index
    if start is not None:
        spans.append({"start": start, "end": len(text), "text": text[start:]})
    return case(name, text, {"spans": spans, "stripped": text.strip()},
                semantics="python-str-semantics, not oracle",
                offset_units=OFFSET_UNITS)


def scalar_mapping(cp: int) -> dict:
    char = chr(cp)
    return {"cp": cp, "lower": char.lower(), "casefold": char.casefold()}


def unicode_inventory() -> tuple[list[int], list[int]]:
    """Exhaustively collect the full-fold table and regex candidate alphabet."""
    table = []
    candidates = []
    for cp in range(0x110000):
        if 0xD800 <= cp <= 0xDFFF:
            continue
        char = chr(cp)
        lower = char.lower()
        if char.casefold() != lower or len(lower) > 1:
            table.append(cp)
        if (lower != char or char.upper() != char or char.title() != char
                or char.casefold() != char):
            candidates.append(cp)
    return table, candidates


def casefold_case(name: str, text: str, **notes) -> dict:
    return case(name, text, {
        "mappings": [scalar_mapping(ord(char)) for char in text],
        "lower": text.lower(),
        "casefold": text.casefold(),
    }, **notes)


def verified_pair(left: int, right: int) -> dict | None:
    a, b = chr(left), chr(right)
    if a.lower() == b.lower():
        return None
    forward = re.fullmatch(re.escape(a), b, re.IGNORECASE) is not None
    backward = re.fullmatch(re.escape(b), a, re.IGNORECASE) is not None
    assert forward == backward, (left, right)
    if not forward:
        return None
    return {"left_cp": left, "right_cp": right, "left": a, "right": b}


def all_ignorecase_pairs(candidates: list[int]) -> list[dict]:
    """Derive small candidate groups, then ask the regex engine for each pair."""
    import _sre
    from re._casefix import _EXTRA_CASES

    # Full str.lower() is not the regex engine's one-code-point lower table:
    # for example, U+0130 expands under str.lower(), but sre folds it to 'i'.
    parent = {}

    def root(cp: int) -> int:
        parent.setdefault(cp, cp)
        while parent[cp] != cp:
            parent[cp] = parent[parent[cp]]
            cp = parent[cp]
        return cp

    for cp, extras in sorted(_EXTRA_CASES.items()):
        for other in extras:
            left, right = root(cp), root(other)
            parent[max(left, right)] = min(left, right)

    groups = defaultdict(list)
    for cp in candidates:
        groups[root(_sre.unicode_tolower(cp))].append(cp)
    pairs = []
    for group in groups.values():
        for left, right in combinations(group, 2):
            pair = verified_pair(left, right)
            if pair is not None:
                pairs.append(pair)
    return sorted(pairs, key=lambda pair: (pair["left_cp"], pair["right_cp"]))


def ignorecase_case(name: str, text: str, pairs: list[dict] | None = None) -> dict:
    if pairs is None:
        pairs = []
        for left, right in combinations(sorted(set(map(ord, text))), 2):
            pair = verified_pair(left, right)
            if pair is not None:
                pairs.append(pair)
    return case(name, text, {"pairs": pairs}, derivation=IGNORECASE_METHOD)


def input_strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for nested in value.values():
            yield from input_strings(nested)


def regex_class_case(name: str, pattern: str, categories: set[str]) -> dict:
    """Freeze every accepted code point as sorted, inclusive ranges."""
    matcher = re.compile(pattern)
    ranges = []
    for cp in range(0x110000):
        char = chr(cp)
        accepted = matcher.fullmatch(char) is not None
        # Independently verify the category definition against the runtime regex.
        assert accepted == (unicodedata.category(char) in categories
                            or (pattern == r"\w" and char == "_")), hex(cp)
        if accepted:
            if ranges and cp == ranges[-1][1] + 1:
                ranges[-1][1] = cp
            else:
                ranges.append([cp, cp])
    return case(name, {"start": 0, "end": 0x110000}, {
        "ranges": ranges,
        "count": sum(end - start + 1 for start, end in ranges),
        "unicode": unicodedata.unidata_version,
    })


def build_vectors() -> dict:
    assert unicodedata.unidata_version == "17.0.0", "Unicode 17.0 oracle required"
    sections = {name: [] for name in (
        "trailer", "split_enrichment", "estimate_tokens", "known_speaker",
        "speaker_turns", "normalized_atom_text", "normalized_terms",
        "source_occurrences", "entity_non_name", "render_peer_attributed_prose",
        "shape", "revision_marker", "casefold_table", "ignorecase_pairs",
        "py_whitespace_tokens", "scanner_unicode_digits",
    )}
    source = "We met Alice in Boston on 2026-10-24 and carried 12 boxes."
    for name, sep in SEPARATORS:
        for field, value in (("entity", "Alice"), ("place", "Boston"),
                             ("date", "2026-10-24"), ("quantity", "12")):
            trailer = f"(*[{sep}{field.upper()}{sep}:{sep}{value}{sep}]*)"
            sections["trailer"].append(trailer_case(f"{name}_{field}", source, trailer))
        trailer = f"(*[ entity: Alice,{sep}place{sep}: Boston, quantity: 12 ]*)"
        sections["trailer"].append(trailer_case(f"{name}_field_delimiter", source, trailer))
        for suffix, text in (
            ("plain", sep + "alpha" + sep + "beta" + sep),
            ("trailer", sep + "alpha" + sep + "(*[ place: Boston ]*)" + sep),
            ("empty", sep),
        ):
            body, enrichment = dpc.split_enrichment(text)
            sections["split_enrichment"].append(case(
                f"{name}_{suffix}", text, {"body": body, "trailer": enrichment}))
            sections["estimate_tokens"].append(case(
                f"{name}_{suffix}", text, dpc.estimate_tokens(text)))
        sections["known_speaker"].extend((
            speaker_case(f"{name}_outer_padding", sep + "User   :" + sep + "Body"),
            speaker_case(f"{name}_tag_internal_padding", "User" + sep + ": Body"),
        ))
        sections["speaker_turns"].extend((
            turns_case(f"{name}_physical_line_padding",
                       sep + "User  :" + sep + "Keep café.\n"
                       + sep + "Assistant :" + sep + "Agreed."),
            turns_case(f"{name}_only_separator", "User: First." + sep + "Assistant: Second."),
        ))
        for kind in ("prose", "list-item", "answer-list-item"):
            prefix = {"prose": "", "list-item": "- ",
                      "answer-list-item": "Assistant: - "}[kind]
            text = prefix + sep + "Straße" + sep + "ſage ﬁle" + sep
            sections["normalized_atom_text"].append(atom_case(f"{name}_{kind}", text, kind))
        sections["normalized_atom_text"].append(atom_case(
            f"{name}_unicode_numbered_list", sep + "٣٤." + sep + "ALPHA" + sep, "list-item"))
        text = sep + "ALPHA" + sep + "Straße ſage ﬁle İNPUT ıdea Kelvin" + sep + "BRAVO" + sep
        sections["normalized_terms"].append(case(name, text, dpc._normalized_terms(text)))
        source_text = "é𐐀;" + sep + sep.join(("Straße", "STRASSE", "ſ", "s", "ı", "İ", "I", "K", "k", "ﬁ", "fi")) + sep
        for query_name, query in (("strasse", "strasse"), ("long_s", "s"),
                                  ("turkish_i", "i"), ("kelvin", "k"),
                                  ("ligature", "fi")):
            sections["source_occurrences"].append(occurrences_case(
                f"{name}_{query_name}", source_text, query))
        for suffix, value in (("non_name", "ſure"), ("name", "Alice")):
            # The explicit 'called' cue makes the non-name predicate decisive:
            # a lower()-only implementation would admit the long-s spelling.
            sections["entity_non_name"].append(trailer_case(
                f"{name}_{suffix}", "We called " + value + " today.",
                "(*[ entity:" + sep + value + sep + " ]*)"))
        text = sep + "Alice: Straße" + sep + "Bob: ſage ﬁle İris ıdea Kelvin" + sep
        sections["render_peer_attributed_prose"].append(case(
            name, text, dpc.render_peer_attributed_prose(text)))
        shape_records = {
            "dialogue": sep.join(("User: First", "Assistant: Second", "User: Third", "Assistant: Fourth")),
            "timeline": sep.join(("2026-10-24 first", "2026-10-25 second", "2026-10-26 third")),
            "outline": sep.join(("Chapter 1", "Section 2", "- first", "- second", "- third")),
            "blank_lines": "Chapter 1" + sep + sep + "Section 2" + sep,
            "tag_padding": sep + "USER   : First\n" + sep + "ASSISTANT : Second",
            "unicode_boundaries": sep.join(("Chapteré ٣٤", "é2026-10-24é", "2026-10-25é note",
                                                  "é٣٤ ٣٤é ٣٤", "éuser@example.é")),
        }
        for suffix, text in shape_records.items():
            sections["shape"].append(case(f"{name}_{suffix}", text, rsc.classify_record(text).as_dict()))
        sections["revision_marker"].extend((
            revision_case(f"{name}_interword", "prefix: revised" + sep + "chapter" + sep + "outline."),
            revision_case(f"{name}_outer", sep + "updated plan" + sep),
        ))
        sections["casefold_table"].append(casefold_case(name, sep + "ßſıİKﬁ" + sep))
        sections["ignorecase_pairs"].append(ignorecase_case(name, sep + "IiİıSsſKkKßẞﬁ" + sep))
        sections["py_whitespace_tokens"].append(whitespace_case(
            name, sep + "café" + sep + "𐐀ALPHA" + sep + "ﬁle" + sep))

    # Placed before the CASE_CHARACTERS entries, not after them, so the new entries
    # fall between existing ones and the regenerated JSON diff is additions only.
    for name, text in TRAILER_LEFTMOST_INPUTS:
        body, enrichment = dpc.split_enrichment(text)
        sections["split_enrichment"].append(case(
            name, text, {"body": body, "trailer": enrichment}))
    for name, char in CASE_CHARACTERS:
        sections["trailer"].append(trailer_case(
            name, "We met Alice.", "(*[ " + char + "ENTITY: Alice ]*)"))
        sections["split_enrichment"].append(case(name, char, dict(zip(
            ("body", "trailer"), dpc.split_enrichment(char)))))
        sections["estimate_tokens"].append(case(name, char, dpc.estimate_tokens(char)))
        sections["known_speaker"].append(speaker_case(name, "U" + char + "er: Body"))
        sections["speaker_turns"].append(turns_case(
            name, "U" + char + "er: First\nAssistant: Second"))
        sections["normalized_atom_text"].append(atom_case(name, char + "ALPHA", "prose"))
        text = char + "AGE Straße STRASSE ſage sage ﬁle file İNPUT ıdea Kelvin"
        sections["normalized_terms"].append(case(name, text, dpc._normalized_terms(text)))
        sections["source_occurrences"].append(occurrences_case(
            name, "é𐐀; " + char + " " + char.upper() + " " + char.casefold(), char))
        sections["entity_non_name"].append(trailer_case(
            name, "We called " + char + "ALPHA today.", "(*[ entity: " + char + "ALPHA ]*)"))
        text = "Alice: " + char + "\nBob: " + char.upper()
        sections["render_peer_attributed_prose"].append(case(name, text, dpc.render_peer_attributed_prose(text)))
        text = char + "ECTION ٣٤\nChapteré 3\nUser: " + char
        sections["shape"].append(case(name, text, rsc.classify_record(text).as_dict()))
        sections["revision_marker"].append(revision_case(name, char + "final plan"))
        sections["casefold_table"].append(casefold_case(name, char))
        sections["ignorecase_pairs"].append(ignorecase_case(name, char + char.upper() + char.casefold()))
        sections["py_whitespace_tokens"].append(whitespace_case(name, " " + char + " café "))

    sections["trailer"].extend((
        trailer_case("empty", source, ""),
        trailer_case("invalid_grammar", source, "entity: Alice"),
        trailer_case("kelvin_opaque_label", source, "(*[ KIND: Alice ]*)"),
        trailer_case("dotted_i_label", source, "(*[ ENTİTY: Alice ]*)"),
        trailer_case("dotless_i_label", source, "(*[ quantıty: 12 ]*)"),
        trailer_case("long_s_label", source, "(*[ ſountry: Boston ]*)"),
    ))
    sections["known_speaker"].extend((
        speaker_case("mixed_ascii_case", "  aSSISTant   : Body"),
        speaker_case("long_s_blocked_by_tag_grammar", "uſer: Body"),
        speaker_case("sharp_s_blocked_by_tag_grammar", "aßistant: Body"),
        speaker_case("named_speaker_number", "Speaker ٣٤: Body"),
        # TAG_LINE has no DOTALL: only a single final LF can follow body text.
        speaker_case("internal_lf_user", "User: foo\nbar"),
        speaker_case("internal_lf_assistant_trailing_lf", "assistant: a\nb\n"),
        speaker_case("internal_lf_after_body_whitespace", "User: \nfoo\nbar"),
        speaker_case("two_trailing_lfs", "User: foo\n\n"),
        speaker_case("trailing_lf_user", "User: foo\n"),
        # The colon's greedy \s* can consume leading LFs; '.' also accepts CR.
        speaker_case("leading_body_lf_user", "User:\nfoo"),
        speaker_case("body_cr_without_lf", "User: foo\rbar"),
    ))
    sections["speaker_turns"].extend((
        turns_case("code_fence", "User: Keep\n```\nAssistant: Fenced\n```\nAssistant: Answer"),
        turns_case("codepoint_offsets", "é𐐀\nUser: café\nAssistant: naïve"),
    ))
    sections["normalized_terms"].append(case(
        "ascii_word_regex_and_stemmer", "we were running jumped cases robots éplané ٣٤",
        dpc._normalized_terms("we were running jumped cases robots éplané ٣٤")))
    for name, source_text, value in (
        ("sharp_s_no_multichar_fold", "Straße STRASSE straße strasse", "strasse"),
        ("sharp_s_reverse", "Straße STRASSE straße strasse", "straße"),
        ("unicode_word_edges", "éplan plané plan éplané", "plan"),
        ("unicode_digit_edges", "é٣٤ ٣٤é ٣٤ 34", "٣٤"),
    ):
        sections["source_occurrences"].append(occurrences_case(name, source_text, value))
    for name, value in (("long_s_sounds_good", "ſounds good"),
                        ("ordinary_non_name", "Sure"), ("ordinary_name", "Alice")):
        sections["entity_non_name"].append(trailer_case(
            name, "We called " + value + " today.", "(*[ entity: " + value + " ]*)"))
    boundary_records = {
        "headings_ascii": "Chapter 3\nSection 4",
        "headings_accented_suffix": "Chapteré 3\nSectioné 4",
        "headings_long_s_ignorecase": "ſection ٣\nſcene ٤",
        "headings_turkish_ignorecase": "TİTLE ٣\ntıtle ٤",
        "dates_ascii": "2026-10-24 first\n2026-10-25 second\n2026-10-26 third",
        "dates_accented_suffix": "2026-10-24é first\n2026-10-25é second\n2026-10-26é third",
        "dates_unicode_digits": "٢٠٢٦-٠٣-٠٤ first\n٢٠٢٦-٠٣-٠٥ second\n٢٠٢٦-٠٣-٠٦ third",
        "dates_accented_prefix": "é2026-10-24 é2026-10-25 é2026-10-26",
        "numbers_unicode": "٣٤ ٣.٤ 34 3.4",
        "numbers_accented_edges": "é٣٤ ٣٤é é34 34é ٣٤ 34",
        "email_unicode_word_edges": "é@é.é émail@example.é",
        "email_nonword_edges": "!@!.! !mail@example.!",
        "unicode_numbered_bullets": "٣. first\n٤. second\n٥. third",
        "unicode_tag_rejected": "uſer: first\naſſiſtant: second\nuſer: third\naſſiſtant: fourth",
    }
    for name, suffix in (("u0903", "ः"), ("u0345", "ͅ"),
                         ("u24b6", "Ⓐ"), ("e_acute", "é")):
        boundary_records[f"dates_suffix_{name}"] = "\n".join(
            f"2026-10-2{i}{suffix} item" for i in (4, 5, 6))
        boundary_records[f"numbers_suffix_{name}"] = f"12{suffix} 34{suffix} 56{suffix}"
        boundary_records[f"emails_suffix_{name}"] = f"user@example.com{suffix}"
        # These also prove that the shared boundary helpers reach the selection sites.
        sections["source_occurrences"].append(occurrences_case(
            f"word_class_suffix_{name}", f"plan{suffix}", "plan"))
    for name, text in boundary_records.items():
        sections["shape"].append(case(name, text, rsc.classify_record(text).as_dict()))
    for name, text in (
        ("ascii", "This is the final plan."),
        ("long_s_ignorecase", "reviſed outline"),
        ("dotless_i_ignorecase", "fınal plan"),
        ("dotted_i_ignorecase", "revİsed draft"),
        ("ligature_no_expansion", "ﬁnal plan"),
        ("accented_left_boundary", "érevised plan"),
        ("accented_right_boundary", "revised plané"),
        ("arabic_digit_left_boundary", "٣revised plan"),
        ("arabic_digit_right_boundary", "revised plan٤"),
        ("multiple_markers_first_span", "𐐀; revised plan, then updated draft"),
    ):
        sections["revision_marker"].append(revision_case(name, text))

    digit_sets = (
        ("ascii", "0123456789"),
        ("arabic_indic", "٠١٢٣٤٥٦٧٨٩"),
        ("devanagari", "०१२३४५६७८९"),
        ("fullwidth", "０１２３４５６７８９"),
        ("mixed", "0١२３4٥६７8٩"),
    )
    # Keep explicit [0-9] classes ASCII while exercising every oracle \d path.
    # The non-BMP prefix makes accidental byte/UTF-16 offsets observable too.
    prefix = "é𐐀; ßſıİKﬁ; "
    for sep_name, sep in SEPARATORS:
        for digits_name, digits in digit_sets:
            mapping = str.maketrans("0123456789", digits)
            number = "0123456789".translate(mapping)
            decimal = "12.34".translate(mapping)
            comma = "56,78".translate(mapping)
            stamp = "2026-10-24T09:38".translate(mapping)
            probes = (
                ("number", "NUMBER_RE", prefix + sep.join((
                    number, decimal, comma, "x" + number, number + "x",
                    "1" + number, number + "2", "² ½ Ⅳ"))),
                ("date", "DATE_RE", prefix + sep.join(text.translate(mapping) for text in (
                    "2026-10-24", "2026-10-24T09:38", "2026-10-24T09:38:57",
                    "1/2/34", "12-3-456", "4/12/2026", "2026", "20260"))),
                ("inline_start", "INLINE_NUMBERED_RE",
                 "12.".translate(mapping) + sep + "first "
                 + "3)".translate(mapping) + sep + "second"),
                ("inline_whitespace", "INLINE_NUMBERED_RE",
                 prefix + sep + "45)".translate(mapping) + sep + "item"),
                ("embedded_fact", "EMBEDDED_USER_FACT_RE",
                 prefix + sep + "log " + stamp + " — UsEr: Saved " + number + " boxes."),
                ("quantity", "QUANTITY_VALUE_RE", "€" + decimal + sep + "kg2"),
                ("quantity_three_units", "QUANTITY_VALUE_RE",
                 "$" + comma + sep + "m/s" + sep + "USD" + sep + "%"),
                ("quantity_ascii_unit", "QUANTITY_VALUE_RE",
                 decimal + sep + "kg" + digits[3]),
                ("word_ascii_class", "WORD_RE", prefix + sep + "Item" + number),
            )
            for probe_name, pattern, text in probes:
                sections["scanner_unicode_digits"].append(scanner_case(
                    f"{sep_name}_{digits_name}_{probe_name}", pattern, text))
    for pattern in ("NUMBER_RE", "DATE_RE", "INLINE_NUMBERED_RE",
                    "EMBEDDED_USER_FACT_RE", "QUANTITY_VALUE_RE"):
        # Superscript digits satisfy str.isdigit(), but never regex \d (Nd).
        text = {
            "NUMBER_RE": "² ½ Ⅳ",
            "DATE_RE": "²²²²-²²-²²T²²:²²",
            "INLINE_NUMBERED_RE": "². item ½) item Ⅳ. item",
            "EMBEDDED_USER_FACT_RE": "²²²²-²²-²²T²²:²² — user: saved.",
            "QUANTITY_VALUE_RE": "€².² kg",
        }[pattern]
        sections["scanner_unicode_digits"].append(scanner_case(
            f"non_nd_{pattern.lower()}", pattern, text))
    # Leftmost-start TRAILER_RE cases. finditer yields the single match the oracle's
    # search takes, from the first valid candidate to the end of the string.
    for name, text in TRAILER_LEFTMOST_INPUTS:
        sections["scanner_unicode_digits"].append(scanner_case(name, "TRAILER_RE", text))
    # TRAILER_RE group 1 is the raw oracle capture, leading run included. That run
    # is Python \s+, which matches U+001C (str.isspace() is true), so the group
    # starts with both the space and the U+001C. Consumers must not trim it.
    sections["scanner_unicode_digits"].append(scanner_case(
        "trailer_raw_group_mixed_space_fs", "TRAILER_RE", "body \u001c (*[ trailer text ]*)\n"))

    table, candidates = unicode_inventory()
    sections["casefold_table"].insert(0, casefold_case(
        "all_casefold_lower_differences_and_multiscalar_lower",
        "".join(map(chr, table)),
        selection="Every non-surrogate cp in 0..0x10FFFF where casefold != lower or len(lower) > 1"))
    sections["ignorecase_pairs"].insert(0, ignorecase_case(
        "all_extra_ignorecase_pairs", "".join(map(chr, candidates)),
        all_ignorecase_pairs(candidates)))
    sections["py_whitespace_tokens"].extend((
        whitespace_case("empty", ""),
        whitespace_case("all_required_whitespace", "".join(sep for _, sep in SEPARATORS)),
        whitespace_case("not_whitespace", "​alpha﻿beta⁠"),
    ))

    for section_name, cases in sections.items():
        assert len({row["name"] for row in cases}) == len(cases), section_name
        strings = [text for row in cases for text in input_strings(row["input"])]
        for name, sep in SEPARATORS:
            assert any(sep in text for text in strings), (section_name, name)
        for name, char in CASE_CHARACTERS:
            assert any(char in text for text in strings), (section_name, name)
    # These LF-anchor probes exercise answer-subatom classification through the
    # public intent-atoms entry, independently of the Unicode inventory above.
    sections["intent_atoms"] = [intent_atoms_case(name, text) for name, text in (
        ("answer_internal_lf", "User: List the steps.\nAssistant: - first\nsecond"),
        ("answer_internal_lf_trailing_lf", "User: List the steps.\nAssistant: - first\nsecond\n"),
        ("answer_internal_lf_numbered", "User: List the steps.\nAssistant: 1. first\nsecond"),
        ("answer_trailing_lf", "User: List the steps.\nAssistant: - first\n"),
        ("answer_single_line", "User: List the steps.\nAssistant: - first"),
    )]
    # Class inventories cover the entire code-point domain rather than text probes.
    sections["regex_word_class"] = [regex_class_case(
        "unicode_17_word", r"\w", {"Lu", "Ll", "Lt", "Lm", "Lo", "Nd", "Nl", "No"})]
    sections["regex_digit_class"] = [regex_class_case("unicode_17_digit", r"\d", {"Nd"})]
    return {"generator": Path(__file__).name, "python": sys.version,
            "unicode": unicodedata.unidata_version, "sections": sections}


def write_regex_tables(vectors: dict) -> None:
    """Emit private/internal port tables from the same exhaustive regex inventory."""
    package_dir = ORACLE_DIR.parents[2]
    word_ranges = vectors["sections"]["regex_word_class"][0]["expected"]["ranges"]
    digit_ranges = vectors["sections"]["regex_digit_class"][0]["expected"]["ranges"]
    header = ("// Generated by Tests/ContextDistillLibTests/Oracle/gen_g16_vectors.py\n"
              f"// with --write-regex-tables under Python {sys.version.split()[0]}, Unicode {unicodedata.unidata_version}.\n"
              "// Inclusive ranges come from exhaustive Python re.fullmatch checks.\n"
              "// Word: L*, Nd, Nl, No, underscore. Digit: Nd.\n"
              "// Frozen data avoids host/toolchain Unicode-version dependence.\n\n")
    swift = header + '''/// Frozen Python regex word membership, with a fast path for ASCII text.
func pythonRegexWordCharacter(_ scalar: Unicode.Scalar) -> Bool {
    let cp = scalar.value
    if cp < 0x80 {
        return (0x30...0x39).contains(cp) || (0x41...0x5A).contains(cp)
            || cp == 0x5F || (0x61...0x7A).contains(cp)
    }
    return pythonRegexClassContains(cp, ranges: pythonRegexWordRanges)
}

/// Frozen Python regex decimal-digit membership (Nd, not str.isdigit()).
func pythonRegexDigitCharacter(_ scalar: Unicode.Scalar) -> Bool {
    let cp = scalar.value
    if cp < 0x80 { return (0x30...0x39).contains(cp) }
    return pythonRegexClassContains(cp, ranges: pythonRegexDigitRanges)
}

/// Find the first inclusive range whose end is not less than the code point.
private func pythonRegexClassContains(_ cp: UInt32, ranges: [(UInt32, UInt32)]) -> Bool {
    var low = 0
    var high = ranges.count
    while low < high {
        let mid = low + (high - low) / 2
        if ranges[mid].1 < cp { low = mid + 1 } else { high = mid }
    }
    return low < ranges.count && ranges[low].0 <= cp
}

'''
    for name, ranges in (("Word", word_ranges), ("Digit", digit_ranges)):
        swift += f"private let pythonRegex{name}Ranges: [(UInt32, UInt32)] = [\n"
        swift += "".join(f"    (0x{start:X}, 0x{end:X}),\n" for start, end in ranges)
        swift += "]\n\n"
    (package_dir / "Sources/ContextDistillLib/PythonRegexClasses.swift").write_text(
        swift, encoding="utf-8")
    rust = header + "const PYTHON_WORD_RANGES: &[(u32, u32)] = &[\n"
    rust += "".join(f"    (0x{start:X}, 0x{end:X}),\n" for start, end in word_ranges)
    rust += "];\n"
    (package_dir / "rust/src/python_regex_classes.rs").write_text(rust, encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write-regex-tables", action="store_true",
                        help="also regenerate the frozen Swift and Rust regex tables")
    args = parser.parse_args()
    vectors = build_vectors()
    if args.write_regex_tables:
        write_regex_tables(vectors)
    output = ORACLE_DIR.parent / "Vectors" / "g16-oracle-parity.json"
    output.write_text(json.dumps(vectors, ensure_ascii=True, sort_keys=True,
                                 indent=2) + "\n", encoding="utf-8")
    print(f"Generated {output.name}: Python {sys.version.split()[0]}, Unicode {vectors['unicode']}")
    for name, cases in sorted(vectors["sections"].items()):
        print(f"  {name}: {len(cases)} cases")
    mappings = vectors["sections"]["casefold_table"][0]["expected"]["mappings"]
    pairs = vectors["sections"]["ignorecase_pairs"][0]["expected"]["pairs"]
    print(f"  exhaustive mappings: {len(mappings)}; extra ignorecase pairs: {len(pairs)}")


if __name__ == "__main__":
    main()
