"""The pieces of manifest_tools.py, one public symbol per module
(constants.py holds the shared constants).

Callers import them through manifest_tools (`import manifest_tools`,
`from manifest_tools import ...`) and run its CLI as
`python3 manifest_tools.py <subcommand>`; this package resolves when
tools/encoder-models is on sys.path.
"""
