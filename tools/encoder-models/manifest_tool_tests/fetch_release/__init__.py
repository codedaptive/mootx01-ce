"""The fetch-release download TestCase test_manifest_tools.py runs, and its setup files.

fetch_standins.py holds the offline HTTP stand-in and the release fixtures;
gh_standin.py holds the gh stand-in. No module here is named test_*.py: test_manifest_tools.py (the
Makefile's test-encoder-tools entry) imports the class so `unittest.main()`
runs it, and pytest collection over tests/ never picks it up.
"""
