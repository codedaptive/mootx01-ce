use super::BlockMask;

impl std::ops::BitAnd for BlockMask {
    type Output = BlockMask;
    #[inline]
    fn bitand(self, rhs: BlockMask) -> BlockMask {
        BlockMask(self.0 & rhs.0)
    }
}
