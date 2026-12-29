"""Wire format types and encoders (QUEUEKIT_INTERFACE § 2 `WireFormat`;
byte-identical across ports, QUEUEKIT_SPEC C-7).

Encoded output is pinned byte for byte by the shared conformance fixtures
in Tests/QueueKitTests/Fixtures/.
"""

from __future__ import annotations

import base64
import json
import math
import re
import unicodedata
import uuid
from dataclasses import dataclass, field
from enum import Enum
from typing import Any

from .errors import DecodingFailed


class ObservationStatus(str, Enum):
    """QUEUEKIT_SPEC I-7 (terminal statuses); shape in QUEUEKIT_INTERFACE § 2.
    Raw values match the signal file `status` field."""

    RUNNING = "running"
    DONE = "done"
    DONE_WITH_CONCERNS = "done_with_concerns"
    NEEDS_CONTEXT = "needs_context"
    BLOCKED = "blocked"

    def is_terminal(self) -> bool:
        return self is not ObservationStatus.RUNNING


@dataclass(frozen=True)
class HLC:
    """Hybrid Logical Clock — must match SubstrateLib HLC bit-for-bit."""

    physical_time: int
    logical_count: int
    node_id: int  # signed Int32

    def __lt__(self, other: "HLC") -> bool:
        return (
            self.physical_time,
            self.logical_count,
            self.node_id,
        ) < (
            other.physical_time,
            other.logical_count,
            other.node_id,
        )


@dataclass(frozen=True)
class ArtifactRef:
    """Tagged union encoded as {"type": ..., "value": ...} per
    QUEUEKIT_INTERFACE § 2 `ArtifactRef`."""

    type: str  # "file_path" | "commit_hash" | "signal_file" | "trajectory_step_id"
    value: str

    def to_wire(self) -> dict[str, str]:
        return {"type": self.type, "value": self.value}


@dataclass
class Job:
    id: str
    stream_id: str
    submitted_at: HLC
    priority: int
    payload: bytes
    extensions: dict[str, Any] = field(default_factory=dict)


@dataclass
class SignalFile:
    job_id: str
    status: ObservationStatus
    artifacts: list[ArtifactRef]
    completed_at: HLC


# -----------------------------------------------------------------
# base64url (RFC 4648 §5), no padding
# -----------------------------------------------------------------


def base64url_encode(data: bytes) -> str:
    s = base64.urlsafe_b64encode(data).decode("ascii")
    return s.rstrip("=")


_BASE64URL_ALPHABET = frozenset(
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_+/")


def base64url_decode(s: str) -> bytes:
    """Decode a base64url string (RFC 4648 §5), padding optional, raising
    ``DecodingFailed`` when it is not one (QUEUEKIT_SPEC I-6): a
    character outside the alphabet ("+" and "/" are read as "-" and "_"),
    "=" anywhere but the end or beyond what completes the final 4-character
    group, or an unpadded length 1 more than a multiple of 4. Unused low bits
    of the last character are ignored. The shape is checked here because
    ``base64.urlsafe_b64decode`` alone discards characters outside the
    alphabet. Pinned by Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv.
    """
    body = s.rstrip("=")
    padding = len(s) - len(body)
    remainder = len(body) % 4
    # Remainder 1 cannot hold a whole byte; padding may only complete the
    # final group (2 after a remainder of 2, 1 after 3, none after 0).
    if remainder == 1 or padding > (4 - remainder) % 4:
        raise DecodingFailed("payload is not base64url")
    if not set(body) <= _BASE64URL_ALPHABET:
        raise DecodingFailed("payload is not base64url")
    return base64.urlsafe_b64decode(body.replace("+", "-").replace("/", "_")
                                    + "=" * ((4 - remainder) % 4))


# -----------------------------------------------------------------
# Filename encoding (SPEC I-4, C-7)
# -----------------------------------------------------------------


# The longest stream id plus job id, in UTF-8 bytes together, that a write
# accepts (QUEUEKIT_SPEC § 6, invalid identifier); the same bound as Swift
# `QueueIdentifier.maxClaimIdentifierUTF8Bytes` and Rust
# `MAX_CLAIM_IDENTIFIER_UTF8_BYTES`. A Python producer shares the maildir with
# Swift and Rust drainers, so it must not write a name their claim rename
# cannot build: `claim/<32 hex>-<HLC, at most 43>-<stream>-<job id>` leaves
# 255 - 33 - 43 - 2 = 177 bytes of NAME_MAX (255) for the two ids. The HLC is
# counted at the 43 characters its field types allow, not the 36 a clock value
# renders at; a UTF-8 byte bound also holds on APFS, whose NAME_MAX counts
# UTF-16 units, because no scalar takes fewer UTF-8 bytes than UTF-16 units.
MAX_CLAIM_IDENTIFIER_UTF8_BYTES = 177

MAX_STREAM_ID_UTF8_BYTES = MAX_CLAIM_IDENTIFIER_UTF8_BYTES - 1


def sortable_hlc(hlc: HLC) -> str:
    phys = f"{hlc.physical_time:016d}"
    logical = f"{hlc.logical_count:08d}"
    # nodeID rendered as unsigned decimal of the Int32 signed value
    unsigned = hlc.node_id & 0xFFFFFFFF
    node = f"{unsigned:010d}"
    return f"{phys}-{logical}-{node}"


def filename_for_job(job: Job) -> str:
    return f"{sortable_hlc(job.submitted_at)}-{job.stream_id}-{job.id}"


# -----------------------------------------------------------------
# JSON encoding (QUEUEKIT_INTERFACE § 2 `WireFormat`)
# -----------------------------------------------------------------


def _hlc_dict(hlc: HLC) -> dict[str, int]:
    return {
        "physical_time": hlc.physical_time,
        "logical_count": hlc.logical_count,
        "node_id": hlc.node_id & 0xFFFFFFFF,
    }


# How a job or signal file's JSON is read (QUEUEKIT_SPEC § 6 Decode, C-8, C-9),
# pinned by the shared fixture Tests/QueueKitTests/Fixtures/json_forms.tsv.
# ``json.loads`` alone differs from that: it takes the last of duplicate keys
# (this port keeps the first), reads NaN and Infinity, reads lone surrogates,
# keeps integers of any size exactly, refuses an integer of more than 4300
# digits even in a key nobody reads, nests as deep as Python's recursion
# allows, and keeps two keys that are equal under Unicode NFC but written
# differently. ``_load``, ``_first_wins`` and the typed readers below close each
# difference. Input is read as strict UTF-8. A value this port never reads (an
# unknown key, a later duplicate) is checked for syntax only; the values it
# reads are checked for surrogates and range.

_INT64 = (-(1 << 63), (1 << 63) - 1)
_INT32 = (-(1 << 31), (1 << 31) - 1)
_INT_TEXT_MAX = len(str(_INT64[0]))
# Deepest nesting of arrays and objects a file may have, the root counting 1.
# A file nested deeper is refused wherever the nesting is.
_MAX_NESTING = 512
# Longest coding path a value inside extensions may sit at, array indices
# counting ("extensions.k" is 2). A deeper value refuses the file, which bounds
# the recursive read.
_MAX_EXTENSION_PATH = 100
_SURROGATE = re.compile("[\ud800-\udfff]")
# The nesting pre-scan's tokens: a JSON string (its escapes included, and an
# unterminated one running to the end of the file) or a bracket. Once a string
# starts, the string branch cannot fail: after its loop the next byte is a
# closing quote, a lone backslash at the end, or the end itself, and each ends
# the match. So nothing is retried and the scan is one linear pass however the
# file is malformed; a pattern that could fail after scanning to the end would
# be retried at every later quote, quadratic time. Plain quantifiers only, so it
# compiles on Python 3.10 (pyproject requires-python).
_SCAN_TOKEN = re.compile(rb'"[^"\\]*(?:\\[\s\S][^"\\]*)*(?:"|\\?\Z)|[\[\]{}]')
_ARTIFACT_TYPES = frozenset({"file_path", "commit_hash", "signal_file", "trajectory_step_id"})


class _NumberText:
    """A number written with a fraction or exponent, kept as its text until a
    field reads it: building a Decimal while parsing would refuse a file whose
    unread key holds an exponent past the decimal module's bound
    (1e9999999999999999999999999)."""

    __slots__ = ("text",)

    def __init__(self, text: str) -> None:
        self.text = text


class _LongInt:
    __slots__ = ("text",)

    def __init__(self, text: str) -> None:
        self.text = text


def _parse_int(text: str) -> int | _LongInt:
    return int(text) if len(text) <= _INT_TEXT_MAX else _LongInt(text)


def _refuse_constant(name: str) -> Any:
    raise DecodingFailed(f"{name} is not JSON")


def _outside_unicode_database(c: str) -> bool:
    """True for a code point this Python's Unicode database leaves
    unassigned (category Cn): one assigned by a newer Unicode version, or by
    none yet. Either way its normalisation is unknown here. Noncharacters are
    unassigned in every version and normalise to themselves, so they are not
    counted."""
    o = ord(c)
    if 0xFDD0 <= o <= 0xFDEF or (o & 0xFFFE) == 0xFFFE:
        return False
    return unicodedata.category(c) == "Cn"


def _key_form(key: str) -> tuple[str, str | None]:
    """The two forms a key is compared in for C-9's NFC rule: the key as
    written with a lone surrogate standing as U+FFFD (so "\\ud800" and
    "\\ufffd" compare as one key for this rule; _first_wins still keeps both
    raw keys, and a lone surrogate in a key that is read is refused anyway),
    and that key's NFC form, None when it holds a code point outside this
    Python's Unicode database. An ASCII key is its own NFC form."""
    if key.isascii():
        return key, key
    written = _SURROGATE.sub("\ufffd", key)
    if any(_outside_unicode_database(c) for c in written):
        return written, None
    return written, unicodedata.normalize("NFC", written)


def _first_wins(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    """An object's members, the first of duplicate keys kept (keys compared
    after unescaping). Two keys equal under Unicode NFC but written differently
    (NFC "é" and NFD "e" + U+0301) raise ``DecodingFailed`` rather than merge
    (QUEUEKIT_SPEC C-9). ``json.loads`` calls this for every
    object in the file, read or not, so the check covers unread objects too.

    A key holding a code point unassigned in this Python's Unicode database
    (``_key_form`` None) cannot be normalised here: an object with such a key
    and any other non-ASCII key is refused, so the key cannot collide unnoticed.
    The refusal is conservative; it may reject a file a newer Unicode version
    would read (QUEUEKIT_SPEC C-9 states the Unicode versions)."""
    out: dict[str, Any] = {}
    written: dict[str, str] = {}
    undecided = False
    non_ascii: set[str] = set()
    for key, value in pairs:
        as_written, form = _key_form(key)
        if not key.isascii():
            non_ascii.add(as_written)
        if form is None:
            undecided = True
        elif written.setdefault(form, as_written) != as_written:
            raise DecodingFailed("two keys of one object are equal under Unicode normalisation")
        if key not in out:
            out[key] = value
    if undecided and len(non_ascii) > 1:
        raise DecodingFailed("a key holds a code point this Unicode database does not know")
    return out


def _nesting_exceeds(data: bytes, limit: int) -> bool:
    """True when ``data`` nests arrays and objects deeper than ``limit``, the
    root counting 1. Brackets inside strings are not counted; a malformed file
    is left to the parser to refuse."""
    depth = 0
    for m in _SCAN_TOKEN.finditer(data):
        if m[0][:1] == b'"':
            continue
        if m[0] in (b"[", b"{"):
            depth += 1
            if depth > limit:
                return True
        else:
            depth = max(depth - 1, 0)
    return False


def _load(data: bytes) -> Any:
    """Parse a job or signal file (see the note above ``_INT64``). Numbers with
    a fraction or exponent arrive as ``_NumberText``, so an integer field reads
    them exactly from their text (``_json_int``) and a huge exponent is never
    built."""
    if _nesting_exceeds(data, _MAX_NESTING):
        raise DecodingFailed(f"nested deeper than {_MAX_NESTING}")
    # Strict UTF-8: json.loads(bytes) would otherwise detect UTF-16 and UTF-32,
    # skip a byte-order mark, and read an encoded surrogate (ED A0 80) through
    # "surrogatepass". A bad byte is a UnicodeDecodeError (a ValueError) and a
    # byte-order mark a JSON error, both refused; see QUEUEKIT_SPEC C-9.
    return json.loads(data.decode("utf-8"), object_pairs_hook=_first_wins, parse_float=_NumberText,
                      parse_int=_parse_int, parse_constant=_refuse_constant)


def _check_keys(obj: dict[str, Any], field: str) -> None:
    """Every key of an object that is read is checked, so a lone surrogate in
    any of them refuses the file."""
    for key in obj:
        if _SURROGATE.search(key):
            raise DecodingFailed(f"a key of '{field}' is not valid Unicode")


def _int_from_number_text(text: str, low: int, high: int) -> int:
    """Read a whole JSON number exactly in decimal, with a written exponent
    from -127 to 127 even for zero. A value with more digits than the bounds of
    [low, high] is refused as out of range before it is built."""
    negative = text.startswith("-")
    body = text[1:] if negative else text
    mantissa, _, exp_text = body.replace("E", "e").partition("e")
    exponent = 0
    for digit in exp_text.lstrip("+-").lstrip("0"):
        exponent = exponent * 10 + int(digit)
        if exponent > 127:
            raise ValueError("exponent too large")
    if exp_text.startswith("-"):
        exponent = -exponent
    int_digits, _, frac_digits = mantissa.partition(".")
    digits = (int_digits + frac_digits).lstrip("0")
    if not digits:
        return 0
    trimmed = digits.rstrip("0")
    scale = exponent - len(frac_digits) + (len(digits) - len(trimmed))
    if scale < 0:
        raise ValueError("non-integer")
    if len(trimmed) + scale > len(str(max(abs(low), abs(high)))):
        raise OverflowError("out of range")
    magnitude = int(trimmed) * 10 ** scale
    return -magnitude if negative else magnitude


def _json_int(value: Any, field: str, low: int, high: int) -> int:
    """Accept only exact whole JSON numbers in [low, high] whose written
    exponent has magnitude at most 127. Refuse booleans and strings."""
    if isinstance(value, bool):
        raise DecodingFailed(f"non-integer '{field}'")
    if isinstance(value, _LongInt):
        raise DecodingFailed(f"'{field}' out of range")
    if isinstance(value, _NumberText):
        try:
            value = _int_from_number_text(value.text, low, high)
        except OverflowError:
            raise DecodingFailed(f"'{field}' out of range") from None
        except ValueError:
            raise DecodingFailed(f"non-integer '{field}'") from None
    if not isinstance(value, int):
        raise DecodingFailed(f"missing or non-integer '{field}'")
    if not low <= value <= high:
        raise DecodingFailed(f"'{field}' out of range")
    return value


def _json_str(value: Any, field: str) -> str:
    """A JSON string: anything else (a number, a list, a missing key) or a lone
    surrogate raises ``DecodingFailed``."""
    if not isinstance(value, str):
        raise DecodingFailed(f"missing or non-string '{field}'")
    if _SURROGATE.search(value):
        raise DecodingFailed(f"'{field}' is not valid Unicode")
    return value


def _hlc(value: Any, field: str) -> HLC:
    """An HLC object at its wire types and ranges: Int64, Int32, and node_id
    written unsigned (UInt32) and held as the signed Int32 with the same bits."""
    if not isinstance(value, dict):
        raise DecodingFailed(f"missing or non-object '{field}'")
    _check_keys(value, field)
    node = _json_int(value.get("node_id"), f"{field}.node_id", 0, 0xFFFF_FFFF)
    return HLC(
        physical_time=_json_int(value.get("physical_time"), f"{field}.physical_time", *_INT64),
        logical_count=_json_int(value.get("logical_count"), f"{field}.logical_count", *_INT32),
        node_id=node if node < 0x80000000 else node - 0x1_0000_0000,
    )


def _extension_value(value: Any, path: int) -> Any:
    """One extensions value at coding path length ``path`` (the extensions
    object itself is 1): no value at a path longer than ``_MAX_EXTENSION_PATH``;
    keys and strings free of lone surrogates; an integer beyond Int64 read as a
    Double, refused beyond a Double's range; a number written with a fraction or
    exponent a float, refused when it overflows (1e400)."""
    if path > _MAX_EXTENSION_PATH:
        raise DecodingFailed(f"extension value nested deeper than {_MAX_EXTENSION_PATH}")
    if isinstance(value, dict):
        _check_keys(value, "extensions")
        return {k: _extension_value(v, path + 1) for k, v in value.items()}
    if isinstance(value, list):
        return [_extension_value(v, path + 1) for v in value]
    if isinstance(value, str):
        return _json_str(value, "extensions")
    if value is None or isinstance(value, bool):
        return value
    if isinstance(value, int):
        return value if _INT64[0] <= value <= _INT64[1] else float(value)
    # _LongInt or _NumberText: Python's float() of the text is the correctly
    # rounded Double; an overflow is inf.
    number = float(value.text)
    if not math.isfinite(number):
        raise DecodingFailed("an extensions number is beyond a Double's range")
    return number


def _canonical_json(obj: Any) -> bytes:
    """Sorted keys, no whitespace, and unescaped slashes, so one object has
    one encoding."""
    return json.dumps(
        obj,
        sort_keys=True,
        separators=(",", ":"),
        ensure_ascii=False,
    ).encode("utf-8")


def encode_job(job: Job) -> bytes:
    obj = {
        "id": job.id,
        "stream_id": job.stream_id,
        "submitted_at": _hlc_dict(job.submitted_at),
        "priority": job.priority,
        "payload": base64url_encode(job.payload),
        "extensions": job.extensions,
    }
    return _canonical_json(obj)


def decode_job(data: bytes) -> Job:
    """Decode a job file, raising ``DecodingFailed`` for any file that does
    not decode: bad JSON, a missing field, a field of the wrong JSON type or
    out of its range (an id that is not a string, a priority of 1.5, "9" or
    true), a ``payload`` that is not base64url, an ``extensions`` that is
    missing or not a JSON object, or any other form QUEUEKIT_SPEC C-9 refuses
    (NaN, a lone surrogate in a value read, nesting deeper than 512). The first
    of duplicate keys wins. A bad payload or extensions is never read as an
    empty payload or an empty map (§ 6 Decode, I-6). The drain then retires the
    file to done/ (B-6).
    """
    try:
        obj = _load(data)
        if not isinstance(obj, dict):
            raise DecodingFailed("job file is not a JSON object")
        _check_keys(obj, "job file")
        # Each field is read at its wire type and range.
        job_id = _json_str(obj.get("id"), "id")
        stream_id = _json_str(obj.get("stream_id"), "stream_id")
        hlc = _hlc(obj.get("submitted_at"), "submitted_at")
        priority = _json_int(obj.get("priority"), "priority", *_INT64)
        payload = base64url_decode(_json_str(obj.get("payload"), "payload"))
        extensions = obj.get("extensions")
        if not isinstance(extensions, dict):
            raise DecodingFailed("missing or non-object 'extensions'")
        return Job(id=job_id, stream_id=stream_id, submitted_at=hlc, priority=priority,
                   payload=payload, extensions=_extension_value(extensions, 1))
    except DecodingFailed:
        raise
    except (ValueError, KeyError, TypeError, AttributeError, ArithmeticError, RecursionError) as e:
        # Bad JSON (json.JSONDecodeError and a bad encoding are ValueErrors) or
        # a structure the checks above did not anticipate: the file does not
        # decode. ArithmeticError is a guard: a numeric error must never escape
        # as anything but DecodingFailed. The message names the error type only.
        raise DecodingFailed(f"job file does not decode: {type(e).__name__}") from e


def encode_signal(sig: SignalFile) -> bytes:
    obj = {
        "job_id": sig.job_id,
        "status": sig.status.value,
        "artifacts": [a.to_wire() for a in sig.artifacts],
        "completed_at": _hlc_dict(sig.completed_at),
    }
    return _canonical_json(obj)


def decode_signal(data: bytes) -> SignalFile:
    """Decode a signal file, raising ``DecodingFailed`` for any file that does
    not decode: a field of the wrong JSON type or out of its range (an HLC field
    written "9", true or 1.5), a ``status`` that is not an ``ObservationStatus``,
    an artifact whose ``type`` is not one of the four, or any other form
    QUEUEKIT_SPEC C-9 refuses. The first of duplicate keys wins."""
    try:
        obj = _load(data)
        if not isinstance(obj, dict):
            raise DecodingFailed("signal file is not a JSON object")
        _check_keys(obj, "signal file")
        job_id = _json_str(obj.get("job_id"), "job_id")
        status_text = _json_str(obj.get("status"), "status")
        if status_text not in {s.value for s in ObservationStatus}:
            raise DecodingFailed("unknown 'status'")
        raw_artifacts = obj.get("artifacts")
        if not isinstance(raw_artifacts, list):
            raise DecodingFailed("missing or non-array 'artifacts'")
        artifacts = []
        for a in raw_artifacts:
            if not isinstance(a, dict):
                raise DecodingFailed("non-object artifact")
            _check_keys(a, "artifacts")
            kind = _json_str(a.get("type"), "artifacts.type")
            value = _json_str(a.get("value"), "artifacts.value")
            if kind not in _ARTIFACT_TYPES:
                raise DecodingFailed("unknown artifact 'type'")
            artifacts.append(ArtifactRef(kind, value))
        return SignalFile(job_id=job_id, status=ObservationStatus(status_text),
                          artifacts=artifacts,
                          completed_at=_hlc(obj.get("completed_at"), "completed_at"))
    except DecodingFailed:
        raise
    except (ValueError, KeyError, TypeError, AttributeError, ArithmeticError, RecursionError) as e:
        raise DecodingFailed(f"signal file does not decode: {type(e).__name__}") from e


def new_job_id() -> str:
    return uuid.uuid4().hex


def new_session_id() -> str:
    return str(uuid.uuid4()).lower()
