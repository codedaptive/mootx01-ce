//! `ShapeLadder`'s reads: the shapes, their extremes and the shape that holds a chunk.

use super::{InferenceShape, ShapeLadder};

impl ShapeLadder {
    /// The shapes, in pick order.
    pub fn shapes(&self) -> &[InferenceShape] {
        &self.shapes
    }

    /// The smallest shape: the one a load probes first.
    pub fn smallest(&self) -> InferenceShape {
        self.shapes[0]
    }

    /// The most rows any shape carries.
    pub fn max_rows(&self) -> usize {
        self.shapes.iter().map(|shape| shape.rows).max().unwrap_or(0)
    }

    /// The most positions any shape carries: the longest input the asset
    /// takes.
    pub fn max_length(&self) -> usize {
        self.shapes.iter().map(|shape| shape.length).max().unwrap_or(0)
    }

    /// The smallest shape holding `rows` inputs of up to `length` positions
    /// (shortest length, then fewest rows), or `None` when none does.
    pub fn shape_holding(&self, rows: usize, length: usize) -> Option<InferenceShape> {
        self.shapes.iter().copied().find(|shape| shape.rows >= rows && shape.length >= length)
    }

    /// The most inputs of up to `length` positions one chunk can carry: the
    /// largest row count among the shapes long enough; 0 when none is.
    pub fn capacity_for_length(&self, length: usize) -> usize {
        self.shapes.iter().filter(|shape| shape.length >= length).map(|shape| shape.rows).max().unwrap_or(0)
    }
}
