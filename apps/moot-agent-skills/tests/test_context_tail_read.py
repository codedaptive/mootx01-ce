import io
import os
import sys
import unittest

HOOKS_DIR = os.path.join(os.path.dirname(__file__), "..", "hooks-src")
sys.path.insert(0, os.path.abspath(HOOKS_DIR))

import estimate_context_tokens as tail_read  # noqa: E402


class RecordingBytesIO(io.BytesIO):
    def __init__(self, contents):
        super().__init__(contents)
        self.read_offsets = []

    def read(self, size=-1):
        self.read_offsets.append(self.tell())
        return super().read(size)


class ContextTailReadTests(unittest.TestCase):
    def test_reverse_lines_stop_reading_before_older_blocks(self):
        contents = b'{"usage":1}\n' + b'1234567\n' * 8 + b'newest'
        stream = RecordingBytesIO(contents)
        lines = tail_read._lines_from_end(stream, 8)

        self.assertEqual(next(lines), "newest")
        self.assertTrue(stream.read_offsets)
        self.assertGreaterEqual(min(stream.read_offsets), 74)

    def test_default_block_size(self):
        self.assertEqual(tail_read.CONTEXT_TAIL_BLOCK_BYTES, 1048576)

    def test_reverse_lines_are_independent_of_block_size(self):
        cases = (
            (b"", [""]),
            (b" head ", ["head"]),
            (b"first\nsecond", ["second", "first"]),
            (b" first \r\n second \n", ["", "second", "", "first"]),
            (b"\rlead\rtail", ["tail", "lead", ""]),
            (b"caf\xc3\xa9\n\xe9\x9b\xaa", ["雪", "café"]),
            (b"bad\xffbyte\rvalid", ["valid", "bad�byte"]),
        )
        for content, expected in cases:
            for block_size in (1, 2, 3, 7, 1024):
                with self.subTest(content=content, block_size=block_size):
                    self.assertEqual(
                        list(tail_read._lines_from_end(io.BytesIO(content), block_size)),
                        expected,
                    )

    def test_usage_sums_numeric_fields_after_individual_int_conversion(self):
        line = ('{"message":{"model":"model-a","usage":{'
                '"input_tokens":100.9,"cache_read_input_tokens":20.8,'
                '"cache_creation_input_tokens":3.7,"output_tokens":4.6,'
                '"other":900}}}')
        self.assertEqual(tail_read._main_chain_usage(line), (127, "model-a"))

    def test_usage_ignores_non_numeric_values(self):
        line = ('{"message":{"usage":{"input_tokens":"900",'
                '"cache_read_input_tokens":null,"cache_creation_input_tokens":{},'
                '"output_tokens":12}}}')
        self.assertEqual(tail_read._main_chain_usage(line), (12, None))

    def test_usage_rejects_nonqualifying_entries(self):
        cases = (
            'not json',
            '{"isSidechain":"yes","message":{"usage":{"input_tokens":5}}}',
            '{"message":null}',
            '{"message":[]}',
            '{"message":{"usage":null}}',
            '{"message":{"usage":[]}}',
            '{"message":{"usage":{"input_tokens":0,"output_tokens":"5"}}}',
            '{"message":{"usage":{"input_tokens":5,"output_tokens":-5}}}',
        )
        for line in cases:
            with self.subTest(line=line):
                self.assertIsNone(tail_read._main_chain_usage(line))

    def test_usage_model_must_be_string(self):
        for model in ('null', '7', '{}'):
            with self.subTest(model=model):
                line = '{"message":{"model":' + model + ',"usage":{"input_tokens":7}}}'
                self.assertEqual(tail_read._main_chain_usage(line), (7, None))

    def test_usage_json_non_object_raises(self):
        parse_usage = tail_read._main_chain_usage
        for line in ('[1,2]', '3', 'null', '"text"'):
            with self.subTest(line=line):
                with self.assertRaises(AttributeError):
                    parse_usage(line)
