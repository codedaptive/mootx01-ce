import re

# Shape of a version. Group 1 is the numeric core ("1", "1.2", "1.2.3").
# Group 2 is an optional prerelease suffix of dot- or hyphen-separated
# alphanumeric runs ("-beta", ".rc.1"). The pattern is used three ways: with
# .search() on `mootx01 --version` output, where the first match is the
# installed version; with .fullmatch() on a release tag, where the whole string
# must conform; and by parse_version().
#
# Group 2 matches empty for a stable release and non-empty for a prerelease.
# That presence is the only thing is_newer() reads: a stable release beats a
# prerelease at the same core. The contents of the suffix are not ordered, so
# "-beta" and "-rc1" compare equal.
#
# [0-9] rather than \d: Python's \d also matches non-ASCII digits, which are
# not version numbers and must not reach the printed notice.
VERSION_RE = re.compile(r"([0-9]+(?:\.[0-9]+)*)((?:[-.][0-9A-Za-z]+)*)")
