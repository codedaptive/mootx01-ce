"""The TestCase classes test_manifest_tools.py runs, one module per behaviour.

No module here is named test_*.py: test_manifest_tools.py (the Makefile's
test-encoder-tools entry) imports each class so `unittest.main()` runs them,
and pytest collection over tests/ never picks them up.
"""
