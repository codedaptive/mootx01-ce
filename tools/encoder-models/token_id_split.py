"""The token-id split the encoder exporters build their graphs around.

The Neural Engine refuses Int32 inputs, and the LLMLingua-2 vocabularies (mBERT about 120,000 ids, XLM-R 250,002)
exceed 16-bit ids, so a token id enters the model as Float16 digit planes and the graph rebuilds the id from them.
Every digit is at most 2047, and Float16 holds every integer up to 2048 exactly, so no digit is rounded.

The forms, their place values and their bounds match ModelRuntimeKit's `TokenIDSplit` (`hiLo`, `base64`): the host
splits the ids there, and the exported graph joins them here.
"""
from __future__ import annotations

import enum


class TokenIdSplit(enum.Enum):
    """A way to write a token id as digit planes, most significant first."""

    # [hi, lo], id = hi * 256 + lo, ids 0..524_287: the Core AI form.
    HI_LO = "hi_lo"
    # [high, mid, low], id = (high * 64 + mid) * 64 + low, ids 0..8_388_607: the ONNX form.
    BASE64 = "base64"

    @property
    def divisors(self) -> tuple:
        """The place value of each plane, most significant first."""
        return (256, 1) if self is TokenIdSplit.HI_LO else (4096, 64, 1)

    @property
    def input_names(self) -> tuple:
        """The graph input name of each plane, most significant first."""
        if self is TokenIdSplit.HI_LO:
            return ("input_hi", "input_lo")
        return ("input_high", "input_mid", "input_low")

    @property
    def _maximum_id(self) -> int:
        # The largest id whose top digit is at most 2047.
        return 2048 * self.divisors[0] - 1

    def digits(self, ids) -> list[list[int]]:
        """The digit planes of `ids`, most significant first; each plane holds one digit per id, in id order.

        Raises ValueError naming the first id that is not an int (a bool is refused), is below 0 or is above the
        form's bound. Every id is checked before any digit is made, so one bad id refuses the whole call.
        """
        ids = list(ids)
        for token_id in ids:
            if isinstance(token_id, bool) or not isinstance(token_id, int) or not 0 <= token_id <= self._maximum_id:
                raise ValueError(f"token id {token_id!r} is not an int in 0..{self._maximum_id} ({self.name})")
        planes = []
        for index, divisor in enumerate(self.divisors):
            above = self.divisors[index - 1] if index else None
            planes.append([(token_id % above if above else token_id) // divisor for token_id in ids])
        return planes

    def join(self, planes):
        """The ids the digit `planes` (most significant first) write: each plane times its place value, summed.

        Works on ints and on int64 torch tensors, so an exported graph rebuilds the ids with it.
        """
        return sum(plane * divisor for plane, divisor in zip(planes, self.divisors))
