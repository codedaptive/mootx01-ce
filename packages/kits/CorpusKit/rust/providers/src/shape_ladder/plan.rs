//! `ShapeLadder::plan`, `ShapeLadder::run_planned` and the chunk close they share.

use corpus_kit::encoder::EncoderError;

use super::{Chunk, InferenceShape, ShapeLadder};

impl ShapeLadder {
    /// Cut inputs of `token_counts` positions into chunks, each on the
    /// smallest shape that holds it. The inputs are visited in token-count
    /// order (ties in input order); a chunk closes when the next input, being
    /// longer, would need a shape that cannot carry the chunk's row count. A
    /// count of 0 (text with no tokens) is planned as 1 position so its row
    /// has a position for the model to read.
    ///
    /// Returns `InferenceFailed` when an input is longer than the asset's
    /// longest shape.
    pub fn plan(&self, token_counts: &[usize]) -> Result<Vec<Chunk>, EncoderError> {
        let mut order: Vec<usize> = (0..token_counts.len()).collect();
        order.sort_by_key(|&index| (token_counts[index], index));
        let max_length = self.max_length();
        let mut chunks = Vec::new();
        let mut current: Vec<usize> = Vec::new();
        let mut current_length = 0;
        for index in order {
            let length = token_counts[index].max(1);
            if length > max_length {
                return Err(EncoderError::InferenceFailed(format!(
                    "an input of {length} positions exceeds the asset's longest shape ({max_length})"
                )));
            }
            if !current.is_empty() && current.len() + 1 > self.capacity_for_length(length) {
                self.close(&mut current, current_length, &mut chunks);
            }
            current.push(index);
            current_length = length;
        }
        if !current.is_empty() {
            self.close(&mut current, current_length, &mut chunks);
        }
        Ok(chunks)
    }

    /// Close the open chunk onto the smallest shape that holds it. Every
    /// input in it fit a shape when it was added, so the shape exists.
    fn close(&self, current: &mut Vec<usize>, length: usize, chunks: &mut Vec<Chunk>) {
        if let Some(shape) = self.shape_holding(current.len(), length) {
            chunks.push(Chunk { indices: std::mem::take(current), shape });
        } else {
            current.clear();
        }
    }

    /// Run `items` in planned chunks and return one result per item in input
    /// order. `run` gets one chunk's items and the shape to pad them onto and
    /// returns the chunk's results in the chunk's order.
    ///
    /// Returns what `plan` or `run` return, or `InferenceFailed` when a chunk
    /// returns a different number of results than it was given.
    pub fn run_planned<Item, Output>(
        &self,
        items: &[Item],
        token_count: impl Fn(&Item) -> usize,
        mut run: impl FnMut(&[&Item], InferenceShape) -> Result<Vec<Output>, EncoderError>,
    ) -> Result<Vec<Output>, EncoderError> {
        let counts: Vec<usize> = items.iter().map(&token_count).collect();
        let mut out: Vec<Option<Output>> = (0..items.len()).map(|_| None).collect();
        for chunk in self.plan(&counts)? {
            let chunk_items: Vec<&Item> = chunk.indices.iter().map(|&index| &items[index]).collect();
            let results = run(&chunk_items, chunk.shape)?;
            if results.len() != chunk.indices.len() {
                return Err(EncoderError::InferenceFailed(format!(
                    "a chunk of {} inputs returned {} results",
                    chunk.indices.len(),
                    results.len()
                )));
            }
            for (index, result) in chunk.indices.iter().zip(results) {
                out[*index] = Some(result);
            }
        }
        // The chunks partition the indices, so every slot is filled.
        Ok(out.into_iter().map(|slot| slot.expect("every planned input has a result")).collect())
    }
}
