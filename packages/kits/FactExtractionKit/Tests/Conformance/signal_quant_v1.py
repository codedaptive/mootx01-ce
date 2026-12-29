#!/usr/bin/env python3
"""Writes signal_quant_v1.json: the score byte boundary table both ports share (FACTEXTRACTIONKIT_SPEC § Finder router,
item 3; the model lab's reference implementation, finders/p2_router.py 7849f4d quant_byte / byte_p).

byte(p) = round(255 * (clamp(logit(p), -8, 8) + 8) / 16), encoded by the 255 boundaries
p_k = sigmoid((k + 0.5) * 16 / 255 - 8), k = 0..254: byte = the number of boundaries at or below p (a p exactly on a
boundary rounds up). The ports hold the boundaries as IEEE-754 bit patterns copied from this vector (a port's own exp
differs from Python's in the last bits). Probes: each boundary (byte k + 1), the double just below it (byte k), 0 and 1; boundary_bits and probe_bits repeat the
doubles as bit patterns for readers whose JSON parser rounds (Foundation's JSONSerialization does).

  python3 signal_quant_v1.py   (writes signal_quant_v1.json beside itself)
"""
import bisect, json, math, struct
from pathlib import Path

BOUNDS = [1 / (1 + math.exp(-((k + 0.5) * 16 / 255 - 8))) for k in range(255)]


def byte(p):
    return bisect.bisect_right(BOUNDS, p)


probes = [[0.0, byte(0.0)], [1.0, byte(1.0)]]
for b in BOUNDS:
    probes.append([b, byte(b)])
    below = math.nextafter(b, 0.0)
    probes.append([below, byte(below)])
out = {'schema_version': 1, 'rule': 'byte(p) = number of boundaries <= p; boundary k = 1 / (1 + exp(-((k + 0.5) * 16 / 255 - 8)))',
       'boundaries': BOUNDS, 'boundary_bits': ['%016x' % struct.unpack('<Q', struct.pack('<d', b))[0] for b in BOUNDS],
       'probes': probes, 'probe_bits': [['%016x' % struct.unpack('<Q', struct.pack('<d', p))[0], b] for p, b in probes]}
Path(__file__).with_suffix('.json').write_text(json.dumps(out, indent=1) + '\n')
