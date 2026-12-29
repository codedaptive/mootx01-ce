from update_check_constants import MAX_VERSION_LENGTH
from version_re import VERSION_RE


def validated_version(raw):
    """Return the accepted version string for raw, or None to discard it.

    The rule: strip surrounding whitespace, drop one leading "v" or "V", then
    accept the rest only if it is at most MAX_VERSION_LENGTH characters and
    fullmatches VERSION_RE. Trailing words, an embedded newline, markup, or an
    over-long string all fail, and the caller then behaves as if there were no
    tag. The length is checked before the regex runs, so the regex never sees a
    long input.

    The return value is the accepted text itself. It is the only form that is
    printed or written to the cache; the raw input is never either.

    Security boundary, in one place: the release response is untrusted, and
    "tag_name" is the only field read from it. Nothing from the response reaches
    stdout except the string this function returns, through the notice in
    main(). A cached "latest_tag" takes the same path, because it is passed
    through here on every read.
    """
    if not isinstance(raw, str):
        return None
    text = raw.strip()
    if text[:1] in ("v", "V"):
        text = text[1:]
    if len(text) > MAX_VERSION_LENGTH:
        return None
    if not VERSION_RE.fullmatch(text):
        return None
    return text
