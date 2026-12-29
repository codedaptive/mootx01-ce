"""QUEUEKIT_SPEC § 6 Decode, I-6: decode refusals in the Python port.

A job file whose ``payload`` is not base64url, or whose ``extensions`` is
missing or not a JSON object, is refused with ``DecodingFailed``, never read
as an empty payload or an empty map. The payload cases come from the shared
fixture Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv.
"""

from __future__ import annotations

import json
import os
import tempfile
from pathlib import Path

import pytest

from queuekit import (
    HLC,
    DecodingFailed,
    FilesystemBackend,
    Job,
    base64url_decode,
    decode_job,
    decode_signal,
    encode_job,
)

FIXTURE = (Path(__file__).resolve().parents[2]
           / "Tests" / "QueueKitTests" / "Fixtures" / "payload_base64url_cases.tsv")


def _cases() -> list[tuple[str, str, bytes | None]]:
    rows = []
    for line in FIXTURE.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        name, text, expected = line.split("\t")
        rows.append((name, text, None if expected == "REFUSED" else bytes.fromhex(expected)))
    return rows


def _job(job_id: str = "j1", phys: int = 1) -> Job:
    return Job(id=job_id, stream_id="s",
               submitted_at=HLC(physical_time=phys, logical_count=0, node_id=1),
               priority=50, payload=b"p", extensions={})


def _wire(job: Job, **fields) -> bytes:
    """A job file's bytes with ``fields`` replaced (``None`` removes the key),
    edited through the json module from a valid encoding."""
    obj = json.loads(encode_job(job))
    for key, value in fields.items():
        if value is None:
            obj.pop(key, None)
        else:
            obj[key] = value
    return json.dumps(obj).encode("utf-8")


def test_fixture_has_every_row():
    assert len(_cases()) == 19


@pytest.mark.parametrize("name,text,expected", _cases())
def test_base64url_decode_matches_the_shared_fixture(name, text, expected):
    if expected is None:
        with pytest.raises(DecodingFailed):
            base64url_decode(text)
    else:
        assert base64url_decode(text) == expected


@pytest.mark.parametrize("name,text,expected", _cases())
def test_decode_job_refuses_an_undecodable_payload(name, text, expected):
    data = _wire(_job(), payload=text)
    if expected is None:
        with pytest.raises(DecodingFailed):
            decode_job(data)
    else:
        assert decode_job(data).payload == expected


@pytest.mark.parametrize("label,value", [
    ("missing", None), ("null", "null"), ("array", [1]), ("string", "x"), ("number", 3),
])
def test_decode_job_refuses_missing_or_non_object_extensions(label, value):
    if value is None:
        data = _wire(_job(), extensions=None)
    elif value == "null":
        obj = json.loads(encode_job(_job()))
        obj["extensions"] = None
        data = json.dumps(obj).encode("utf-8")
    else:
        data = _wire(_job(), extensions=value)
    with pytest.raises(DecodingFailed):
        decode_job(data)


@pytest.mark.parametrize("label,data", [
    ("not json", b"{not json"),
    ("not an object", b"[1, 2]"),
    ("missing payload", None),
])
def test_decode_job_refuses_any_file_that_does_not_decode(label, data):
    if data is None:
        data = _wire(_job(), payload=None)
    with pytest.raises(DecodingFailed):
        decode_job(data)


@pytest.mark.parametrize("field,value", [
    ("id", 5), ("stream_id", [1]), ("priority", 1.5),
    ("priority", "9"), ("priority", True), ("priority", 1e19),
    ("submitted_at", {"physical_time": 1, "logical_count": 0, "node_id": -1}),
    ("submitted_at", {"physical_time": 1, "logical_count": 0, "node_id": 1 << 32}),
    ("submitted_at", {"physical_time": 1, "logical_count": 1 << 31, "node_id": 1}),
    ("submitted_at", {"physical_time": "1", "logical_count": 0, "node_id": 1}),
    ("submitted_at", [1]),
])
def test_decode_job_refuses_a_field_of_the_wrong_type_or_range(field, value):
    """Each field is read at its wire type and range; ``int()`` never coerces a value."""
    with pytest.raises(DecodingFailed):
        decode_job(_wire(_job(), **{field: value}))


NUMBER_FORMS = FIXTURE.with_name("integer_field_number_forms.tsv")


def _number_forms() -> list[tuple[str, ...]]:
    return [tuple(line.split("\t")) for line in NUMBER_FORMS.read_text(encoding="utf-8").splitlines()
            if line and not line.startswith("#")]


def _with_priority(raw: str) -> bytes:
    """A job file whose priority is the number ``raw`` as written. Built by
    literal substitution because json.dumps cannot write 1e2 or
    9007199254740993.0."""
    text = encode_job(_job()).decode("utf-8")
    assert '"priority":50' in text
    return text.replace('"priority":50', f'"priority":{raw}').encode("utf-8")


def test_number_forms_fixture_has_every_row():
    assert len(_number_forms()) == 37


@pytest.mark.parametrize("name,raw,swift,rust,expected", _number_forms())
def test_integer_field_reads_the_shared_number_forms(name, raw, swift, rust, expected):
    assert expected == rust == swift, name
    if expected == "REFUSED":
        with pytest.raises(DecodingFailed):
            decode_job(_with_priority(raw))
    else:
        assert decode_job(_with_priority(raw)).priority == int(expected)


@pytest.mark.parametrize("raw", ["1" + "0" * 100_000 + ".0", "1" * 5_000 + ".0", "-" + "9" * 21 + "e0",
                                 "9" * 100_000])
def test_a_long_whole_number_is_out_of_range(raw):
    with pytest.raises(DecodingFailed, match="'priority' out of range"):
        decode_job(_with_priority(raw))


def test_an_out_of_range_integer_names_the_range():
    sa = {"physical_time": 1, "logical_count": 0, "node_id": 1 << 32}
    with pytest.raises(DecodingFailed, match="'submitted_at.node_id' out of range"):
        decode_job(_wire(_job(), submitted_at=sa))


def test_decode_job_reads_the_unsigned_node_id_as_signed():
    sa = {"physical_time": 1, "logical_count": 0, "node_id": 0xFFFF_FFFF}
    assert decode_job(_wire(_job(), submitted_at=sa)).submitted_at.node_id == -1


def test_decode_job_reads_an_object_extensions():
    assert decode_job(_wire(_job(), extensions={"k": "v"})).extensions == {"k": "v"}
    nested = {"f": 1.5, "i": 2, "l": [0.1, {"g": 1e300}]}
    read = decode_job(_wire(_job(), extensions=nested)).extensions
    assert read == nested and type(read["f"]) is float and type(read["l"][1]["g"]) is float
    assert decode_job(_wire(_job(), extensions={})).extensions == {}


# A payload with excess padding ("cA===") must be refused, not read as b"p";
# an extensions value that is not an object is refused the same way.
@pytest.mark.parametrize("field,value", [("payload", "cA==="), ("extensions", [1])])
def test_drain_retires_a_refused_job_and_never_hands_it_out(field, value):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        backend = FilesystemBackend(root, node_id=1)
        good, bad = _job("good", 1), _job("bad", 2)
        backend.write(good)
        backend.write(bad)
        name = next(n for n in os.listdir(root / "new") if "bad" in n)
        (root / "new" / name).write_bytes(_wire(bad, **{field: value}))
        first = backend.drain_available()
        assert [j.id for j, _ in first] == ["good"]
        assert any("bad" in n for n in os.listdir(root / "done"))
        assert not any("bad" in n for n in os.listdir(root / "cur"))
        assert backend.drain_available() == []


# ---------------------------------------------------------------------------
# QUEUEKIT_SPEC C-9: the shared JSON-forms fixture (json_forms.tsv).
# ---------------------------------------------------------------------------

JSON_FORMS = FIXTURE.with_name("json_forms.tsv")


def _expand_nest(s: str) -> str:
    """"{NEST:N}" stands for N "[" then N "]"; "{ZEROS:N}" for N "0"."""
    import re
    s = re.sub(r"\{ZEROS:(\d+)\}", lambda m: "0" * int(m[1]), s)
    return re.sub(r"\{NEST:(\d+)\}", lambda m: "[" * int(m[1]) + "]" * int(m[1]), s)


def _file_bytes(text: str) -> bytes:
    """"{BOM}" is U+FEFF; a text beginning "{UTF16LE}" / "{UTF16BE}" is the
    rest encoded as UTF-16; any other text is UTF-8."""
    text = text.replace("{BOM}", "\ufeff")
    if text.startswith("{UTF16LE}"):
        return text[len("{UTF16LE}"):].encode("utf-16-le")
    if text.startswith("{UTF16BE}"):
        return text[len("{UTF16BE}"):].encode("utf-16-be")
    return text.encode("utf-8")


def test_json_forms_encoding_placeholders_produce_their_bytes():
    assert _file_bytes("{UTF16LE}{BOM}{")[:4] == b"\xff\xfe{\x00"
    assert _file_bytes("{UTF16BE}{") == b"\x00{"
    assert _file_bytes("{BOM}{") == b"\xef\xbb\xbf{"


def _json_forms() -> list[tuple[str, str, str, str]]:
    rows, base = [], {}
    for line in JSON_FORMS.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        name, target, old, new, expected = line.split("\t")
        if old == "-":
            base[target] = new
            text = new
        else:
            assert base[target].count(old) == 1, name
            text = base[target].replace(old, _expand_nest(new))
        rows.append((name, target, text, _expand_nest(expected)))
    return rows


def test_json_forms_fixture_has_every_row():
    assert len(_json_forms()) == 128


def _reading(job_or_signal, field: str):
    if isinstance(job_or_signal, Job):
        j = job_or_signal
        return {"stream_id": j.stream_id, "id": j.id, "priority": str(j.priority),
                "node_id": str(j.submitted_at.node_id),
                "physical_time": str(j.submitted_at.physical_time),
                "payload": j.payload.hex()}[field]
    s = job_or_signal
    return {"job_id": s.job_id, "status": s.status.value,
            "node_id": str(s.completed_at.node_id),
            "physical_time": str(s.completed_at.physical_time),
            "artifacts": ",".join(f"{a.type}:{a.value}" for a in s.artifacts)}[field]


@pytest.mark.parametrize("name,target,text,expected", _json_forms())
def test_json_forms_read_as_the_shared_fixture_says(name, target, text, expected):
    decode = decode_job if target == "job" else decode_signal
    data = _file_bytes(text)
    if expected == "REFUSED":
        with pytest.raises(DecodingFailed):
            decode(data)
        return
    read = decode(data)
    field, value = expected.split("=", 1)
    if field == "ext":
        want = json.loads(value)
        assert read.extensions == want
        assert _types(read.extensions) == _types(want), name
    elif field.startswith("ext."):
        got = read.extensions[field[4:]]
        assert type(got) is float and got == float(value.removeprefix("float:")), name
    else:
        assert _reading(read, field) == value, name


def _types(v):
    """The value with every leaf replaced by its type, so 1 and 1.0 differ."""
    if isinstance(v, dict):
        return {k: _types(x) for k, x in v.items()}
    if isinstance(v, list):
        return [_types(x) for x in v]
    return type(v)


def test_a_signal_file_that_does_not_decode_raises_decoding_failed():
    for data in (b"", b"[]", b'{"job_id":"j1"}', b"\xff"):
        with pytest.raises(DecodingFailed):
            decode_signal(data)


def test_an_unterminated_string_of_escaped_quotes_is_refused():
    for data in (b'{"x":"' + b'\\"' * 500_000, b'["a\\' + b'"\\' * 350_000):
        with pytest.raises(DecodingFailed):
            decode_job(data)


@pytest.mark.parametrize("raw,expected", [
    ("1e000000000000000002", 100), ("100e-0000000000000000002", 1),
    ("1e9999999999999999999999999", None), ("0e-99999999999999999999", None),
    ("1e-9999999999999999999999999", None), ("-1e999999999", None),
])
def test_an_exponent_of_any_length_is_read_from_its_text(raw, expected):
    if expected is None:
        with pytest.raises(DecodingFailed):
            decode_job(_with_priority(raw))
    else:
        assert decode_job(_with_priority(raw)).priority == expected


def test_a_file_that_is_not_strict_utf8_is_refused():
    """QUEUEKIT_SPEC C-9: a byte-order mark, UTF-16, UTF-32 and an encoded
    surrogate are refused."""
    text = encode_job(_job()).decode("utf-8")
    good = text.encode("utf-8")
    assert decode_job(good).id == "j1"
    surrogate = text.replace('"extensions":{}', '"extensions":{},"zz":"\x00"').encode("utf-8")
    surrogate = surrogate.replace(b"\x00", b"\xed\xa0\x80")
    for data in (b"\xef\xbb\xbf" + good, text.encode("utf-16-le"), text.encode("utf-16"),
                 text.encode("utf-32"), surrogate):
        with pytest.raises(DecodingFailed):
            decode_job(data)


def test_negative_zeros_under_a_long_key_and_at_the_deepest_nesting_decode():
    text = encode_job(_job()).decode("utf-8")
    key = "k" * (256 * 1024)
    zeros = ",".join(["-0"] * 85_000)
    wide = text.replace('"extensions":{}',
                        f'"extensions":{{"{key}":[{zeros}]}},"zz":{{"{key}":[{zeros}]}}')
    level = ",".join(["-0"] * 100)
    deep = text.replace('"extensions":{}', '"extensions":{},"zz":' + ("[" + level + ",") * 510 + "0" + "]" * 510)
    job = decode_job(wide.encode("utf-8"))
    decode_job(deep.encode("utf-8"))
    values = job.extensions[key]
    assert len(values) == 85_000 and all(type(v) is int and v == 0 for v in values)
