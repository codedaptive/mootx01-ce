use super::BlockMask;

impl std::ops::BitOrAssign for BlockMask {
    #[inline]
    fn bitor_assign(&mut self, rhs: BlockMask) {
        self.0 |= rhs.0;
    }
}
