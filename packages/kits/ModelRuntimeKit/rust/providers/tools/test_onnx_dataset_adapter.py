"""Pure input-framing proof; no torch, ONNX session, or model weights loaded."""
import json
import os
import unittest
from pathlib import Path
from export_llmlingua_onnx import frame_tested_ids, DATASET_ADAPTER_VERSION


class DatasetAdapterTest(unittest.TestCase):
    @unittest.skipUnless(os.environ.get('LLMLINGUA_DATASET_FIXTURES'), 'needs external LLMLingua dataset fixtures')
    def test_paired_upstream_inputs(self):
        root = Path(os.environ['LLMLINGUA_DATASET_FIXTURES'])
        for family, filename in [
            ('mbert', 'mbert-paired-upstream.json'),
            ('xlmr', 'xlmr-paired-upstream.json'),
            ('mbert', 'mbert-boundary-paired-upstream.json'),
        ]:
            fixture = json.loads((root / filename).read_text())
            for call in fixture['calls']:
                request = call['request']
                ids = request['input_ids']
                mask = request['attention_mask']
                active = sum(mask)
                end = active if active == 512 else active - 1
                content = ids[1:end]
                framed, framed_mask = frame_tested_ids(content, family)
                if family != 'xlmr':
                    self.assertEqual((framed, framed_mask), (ids, mask))
                    continue
                self.assertEqual(framed[1:end], content)
                self.assertEqual(framed_mask, mask)
                self.assertEqual(framed[0], 0)
                if active < 512:
                    self.assertEqual(framed[active - 1], 2)
                self.assertEqual(framed[active:], [1] * (512 - active))
        self.assertEqual(DATASET_ADAPTER_VERSION, '2')


if __name__ == '__main__':
    unittest.main()
