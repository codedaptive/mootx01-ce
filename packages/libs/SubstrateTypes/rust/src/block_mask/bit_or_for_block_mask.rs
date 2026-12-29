use super::BlockMask;

impl std::ops::BitOr for BlockMask {
    type Output = BlockMask;
    #[inline]
    fn bitor(self, rhs: BlockMask) -> BlockMask {
        BlockMask(self.0 | rhs.0)
    }
}
