import os
import sys
import tempfile
import unittest
from contextlib import nullcontext
from unittest.mock import patch

# MOOT_HOOKS_DIR (when set) points the tests at the shipped single-file hooks;
# otherwise they load the source modules in hooks-src.
SHIPPED_HOOKS_DIR = os.environ.get("MOOT_HOOKS_DIR")
HOOKS_DIR = SHIPPED_HOOKS_DIR or os.path.join(os.path.dirname(__file__), "..", "..", "hooks-src")
sys.path.insert(0, os.path.abspath(HOOKS_DIR))

import moot_hooks  # noqa: E402

# The shipped moot_hooks.py holds the tail reader in its own globals, so the
# patches and calls below target moot_hooks in that mode and estimate_context_tokens
# otherwise.
if SHIPPED_HOOKS_DIR:
    tail_read = moot_hooks
else:
    import estimate_context_tokens as tail_read  # noqa: E402


class RecordingFile:
    def __init__(self, file, read_offsets):
        self.file = file
        self.read_offsets = read_offsets

    def __enter__(self):
        self.file.__enter__()
        return self

    def __exit__(self, *args):
        return self.file.__exit__(*args)

    def __getattr__(self, name):
        return getattr(self.file, name)

    def __iter__(self):
        return self

    def __next__(self):
        self.read_offsets.append(self.file.tell())
        return next(self.file)

    def read(self, *args):
        self.read_offsets.append(self.file.tell())
        return self.file.read(*args)

    def readline(self, *args):
        self.read_offsets.append(self.file.tell())
        return self.file.readline(*args)

    def readlines(self, *args):
        self.read_offsets.append(self.file.tell())
        return self.file.readlines(*args)


class ContextMeterTailReadTests(unittest.TestCase):
    def test_newest_usage_does_not_read_early_file_blocks(self):
        contents = (b'{"message":{"usage":{"input_tokens":1}}}\n'
                    + b'filler line\n' * 1024
                    + b'{"message":{"model":"tail","usage":{"input_tokens":42}}}')
        read_offsets = []
        with tempfile.TemporaryDirectory() as directory:
            path = os.path.join(directory, "transcript.jsonl")
            with open(path, "wb") as transcript:
                transcript.write(contents)
            with patch.object(tail_read, "CONTEXT_TAIL_BLOCK_BYTES", 64), \
                 patch.object(tail_read, "open", create=True,
                              side_effect=lambda *args, **kwargs: RecordingFile(
                                  open(*args, **kwargs), read_offsets)):
                self.assertEqual(tail_read.estimate_context_tokens(path), (42, "tail"))

        self.assertTrue(read_offsets)
        self.assertGreaterEqual(min(read_offsets), 4096)

    def estimate_transcript(self, contents, small_blocks=False):
        with tempfile.TemporaryDirectory() as directory:
            path = os.path.join(directory, "transcript.jsonl")
            with open(path, "wb") as transcript:
                transcript.write(contents)
            block_size = (patch.object(tail_read, "CONTEXT_TAIL_BLOCK_BYTES", 16, create=True)
                          if small_blocks else nullcontext())
            with block_size:
                return tail_read.estimate_context_tokens(path)

    def test_empty_and_missing_paths_return_none(self):
        self.assertEqual(tail_read.estimate_context_tokens(None), (None, None))
        self.assertEqual(tail_read.estimate_context_tokens(""), (None, None))
        with tempfile.TemporaryDirectory() as directory:
            self.assertEqual(
                tail_read.estimate_context_tokens(os.path.join(directory, "missing")),
                (None, None),
            )

    def test_no_qualifying_entry_returns_none(self):
        for contents in (b"", b'not json\n{"message":{"usage":{"input_tokens":0}}}\n'):
            for small_blocks in (False, True):
                with self.subTest(contents=contents, small_blocks=small_blocks):
                    self.assertEqual(self.estimate_transcript(contents, small_blocks), (None, None))

    def test_newest_qualifying_entry_skips_newer_nonqualifying_lines(self):
        contents = (b'{"message":{"model":"older","usage":{"input_tokens":11}}}\n'
                    b'{"message":{"model":"newest","usage":{"input_tokens":1000,'
                    b'"cache_read_input_tokens":200,"cache_creation_input_tokens":30,'
                    b'"output_tokens":4}}}\n'
                    b'{"isSidechain":true,"message":{"usage":{"input_tokens":9999}}}\n'
                    b'{"message":{"usage":{"input_tokens":0}}}\nnot json\n')
        for small_blocks in (False, True):
            with self.subTest(small_blocks=small_blocks):
                self.assertEqual(self.estimate_transcript(contents, small_blocks), (1234, "newest"))

    def test_newer_non_object_returns_none(self):
        contents = b'{"message":{"model":"m","usage":{"input_tokens":7}}}\n[1,2]\n'
        for small_blocks in (False, True):
            with self.subTest(small_blocks=small_blocks):
                self.assertEqual(self.estimate_transcript(contents, small_blocks), (None, None))

    def test_older_non_object_does_not_hide_newest_entry(self):
        contents = b'3\n{"message":{"model":"m","usage":{"input_tokens":7}}}\n'
        for small_blocks in (False, True):
            with self.subTest(small_blocks=small_blocks):
                self.assertEqual(self.estimate_transcript(contents, small_blocks), (7, "m"))

    def test_small_blocks_preserve_multibyte_model_in_crlf_transcript(self):
        contents = (b'{"message":{"model":"old","usage":{"input_tokens":2}}}\r\n'
                    b'{"message":{"model":"caf\xc3\xa9-\xe9\x9b\xaa",'
                    b'"usage":{"input_tokens":42}}}\r\n'
                    b'{"isSidechain":true,"message":{"usage":{"input_tokens":99}}}\r\n')
        for small_blocks in (False, True):
            with self.subTest(small_blocks=small_blocks):
                self.assertEqual(self.estimate_transcript(contents, small_blocks), (42, "café-雪"))
