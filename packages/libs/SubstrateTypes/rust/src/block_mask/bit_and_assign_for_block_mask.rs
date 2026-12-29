use super::BlockMask;

impl std::ops::BitAndAssign for BlockMask {
    #[inline]
    fn bitand_assign(&mut self, rhs: BlockMask) {
        self.0 &= rhs.0;
    }
}
