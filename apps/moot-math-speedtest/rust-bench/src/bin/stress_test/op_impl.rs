use super::op::Op;

impl Op {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Op::HammingDistanceBatch => "hamming_distance_batch",
            Op::SimhashBlockBatch => "simhash_block_batch",
            Op::OrReduceBatch => "or_reduce_batch",
        }
    }
    pub(crate) fn cli_name(&self) -> &'static str {
        match self {
            Op::HammingDistanceBatch => "hamming",
            Op::SimhashBlockBatch => "simhash",
            Op::OrReduceBatch => "or_reduce",
        }
    }
    pub(crate) fn parse_cli(s: &str) -> Option<Self> {
        match s {
            "hamming" => Some(Op::HammingDistanceBatch),
            "simhash" => Some(Op::SimhashBlockBatch),
            "or_reduce" | "or-reduce" => Some(Op::OrReduceBatch),
            _ => None,
        }
    }
    /// Whether the op belongs to the Hamming family (SPEC § 5 B-3): the ops built
    /// on `hamming_distance_256` and its batch form. They are the only ops the
    /// avx512 kernel accelerates. Its `simhash_block` and `or_reduce_256` run the
    /// scalar code (substrate-kernel `kernel_avx512.rs`), so `--kernel avx512`
    /// skips every op this returns false for. The match lists every op, with no
    /// wildcard arm, so a new op cannot compile without a ruling here.
    pub(crate) fn is_hamming_family(&self) -> bool {
        match self {
            Op::HammingDistanceBatch => true,
            Op::SimhashBlockBatch | Op::OrReduceBatch => false,
        }
    }
}
