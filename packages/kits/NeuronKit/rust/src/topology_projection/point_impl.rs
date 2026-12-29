// topology_projection/point_impl.rs
//
// Inherent impl of `Point`.

use super::Point;

impl Point {
    pub(super) fn zero() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
    pub(super) fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
    pub(super) fn scale(self, value: f64) -> Self {
        Self {
            x: self.x * value,
            y: self.y * value,
            z: self.z * value,
        }
    }
    pub(super) fn bounded(self) -> Self {
        Self {
            x: self.x.clamp(-0.98, 0.98),
            y: self.y.clamp(-0.78, 0.78),
            z: self.z.clamp(-0.82, 0.82),
        }
    }
}
