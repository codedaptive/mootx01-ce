use super::CountVector256;
use std::ops::Add;

impl Add for CountVector256 {
    type Output = CountVector256;
    /// `a + b` is the elementwise count sum with n summed.
    fn add(self, rhs: CountVector256) -> CountVector256 {
        let mut result = self;
        result.merge(&rhs);
        result
    }
}
