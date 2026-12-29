"""Tests for moot_hooks.py — estimate_context_tokens, the context meter's
read of the transcript's tail.

Run with:
    python3 -m unittest discover -s distribution/plugin/tests -p "test_*.py"
"""
import json
import os
import tempfile
import unittest
from unittest.mock import patch

from context_meter_support import _usage_entry, moot_hooks


class TestTailRead(unittest.TestCase):
    def setUp(self):
        self.tempdir = tempfile.TemporaryDirectory(prefix="moot-tail-")
        self.addCleanup(self.tempdir.cleanup)
        self.path = os.path.join(self.tempdir.name, "transcript.jsonl")

    def write(self, data):
        with open(self.path, "wb") as fh:
            fh.write(data)
        return self.path

    def test_large_transcript_reads_only_the_tail(self):
        block = 4096
        old = (_usage_entry("old", 7) + "\n").encode()
        winner = (_usage_entry("new", 12345) + "\n").encode()
        self.write(old * 4000 + winner + b'  \n')
        self.assertGreaterEqual(os.path.getsize(self.path), 100 * block)
        real_open = open
        bytes_read = [0]

        class CountingFile:
            def __init__(self, fh):
                self.fh = fh

            def __enter__(self):
                self.fh.__enter__()
                return self

            def __exit__(self, *args):
                return self.fh.__exit__(*args)

            def __getattr__(self, name):
                return getattr(self.fh, name)

            def count(self, data):
                bytes_read[0] += len(data.encode("utf-8") if isinstance(data, str) else data)
                return data

            def read(self, *args):
                return self.count(self.fh.read(*args))

            def readline(self, *args):
                return self.count(self.fh.readline(*args))

            def __iter__(self):
                return self

            def __next__(self):
                return self.count(next(self.fh))

        def counting_open(*args, **kwargs):
            return CountingFile(real_open(*args, **kwargs))

        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", block, create=True), \
             patch("moot_hooks.open", create=True, side_effect=counting_open):
            result = moot_hooks.estimate_context_tokens(self.path)
        self.assertEqual(result, (12345, "new"))
        self.assertLessEqual(bytes_read[0], 2 * block + 3)

    def test_large_newest_sidechain_is_skipped(self):
        content = (_usage_entry("main", 420) + "\n" +
                   _usage_entry("s" * 300, 999, sidechain=True) + "\n").encode()
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (420, "main"))

    def test_entry_crosses_block_boundary(self):
        content = (_usage_entry("boundary", 73) + "\n" + " " * 30).encode()
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (73, "boundary"))

    def test_entry_longer_than_several_blocks(self):
        model = "long-" + "m" * 300
        content = (_usage_entry(model, 876) + "\n").encode()
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)),
                             (876, "long-" + "m" * 300))

    def test_utf8_character_split_across_block_boundary(self):
        line = json.dumps({"message": {"model": "café", "usage": {"input_tokens": 62}}},
                          ensure_ascii=False).encode("utf-8")
        index = line.index("é".encode("utf-8"))
        padding = (-(len(line) + 1 - index - 1)) % 64
        content = line + b"\n" + b" " * padding
        self.assertEqual((len(content) - index - 1) % 64, 0)
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (62, "café"))

    def test_universal_newline_endings(self):
        for ending in (b"\n", b"\r", b"\r\n"):
            with self.subTest(ending=ending):
                content = (_usage_entry("old", 11).encode() + ending +
                           _usage_entry("new", 52).encode() + ending)
                with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
                    self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (52, "new"))

    def test_zero_total_does_not_replace_older_usage(self):
        content = (_usage_entry("older", 54) + "\n" + _usage_entry("zero", 0) + "\n").encode()
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (54, "older"))

    def test_newer_malformed_lines_are_skipped(self):
        for tail in (b"not-json\n", b'{"message": {'):
            with self.subTest(tail=tail):
                content = _usage_entry("older", 91).encode() + b"\n" + tail
                with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
                    self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (91, "older"))

    def test_older_non_object_does_not_hide_winner(self):
        content = b"[1]\n" + _usage_entry("winner", 231).encode() + b"\n"
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (231, "winner"))

    def test_older_overflow_does_not_hide_winner(self):
        content = (b'{"message":{"usage":{"input_tokens":1e400}}}\n' +
                   _usage_entry("winner", 232).encode() + b"\n")
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (232, "winner"))

    def test_newer_non_object_aborts_scan(self):
        content = _usage_entry("older", 231).encode() + b"\n[1]\n"
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (None, None))

    def test_newer_overflow_aborts_scan(self):
        content = (_usage_entry("older", 232).encode() +
                   b'\n{"message":{"usage":{"input_tokens":1e400}}}\n')
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (None, None))

    def test_no_answer_for_empty_missing_or_non_usage(self):
        for content in (b"", b'{}\n{"message":{"usage":{}}}\n'):
            with self.subTest(content=content):
                self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (None, None))
        self.assertEqual(moot_hooks.estimate_context_tokens(os.path.join(self.tempdir.name, "missing")),
                         (None, None))
        self.assertEqual(moot_hooks.estimate_context_tokens(None), (None, None))
        self.assertEqual(moot_hooks.estimate_context_tokens(""), (None, None))

    def test_open_oserror_returns_no_answer(self):
        with patch("moot_hooks.open", create=True, side_effect=OSError("unreadable")):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.path), (None, None))

    def test_usage_numeric_values_and_non_string_model(self):
        content = (b'{"message":{"model":12,"usage":{"input_tokens":3.9,'
                   b'"cache_read_input_tokens":true,"cache_creation_input_tokens":2.8,'
                   b'"output_tokens":"100"}}}\n')
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (6, None))

    def test_invalid_utf8_is_replaced_in_model(self):
        content = b'{"message":{"model":"bad\xffmodel","usage":{"output_tokens":5}}}\n'
        with patch.object(moot_hooks, "CONTEXT_TAIL_BLOCK_BYTES", 64, create=True):
            self.assertEqual(moot_hooks.estimate_context_tokens(self.write(content)), (5, "bad�model"))


if __name__ == "__main__":
    unittest.main()
