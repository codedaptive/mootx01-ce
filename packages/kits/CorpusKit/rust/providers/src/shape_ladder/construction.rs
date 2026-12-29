//! `ShapeLadder`'s constructors: from shapes, entrypoint names or graph file names.

use corpus_kit::encoder::EncoderError;

use super::{InferenceShape, ShapeLadder};

impl ShapeLadder {
    /// The ladder of these shapes, in any order; duplicates collapse.
    ///
    /// Returns `LoadFailed` when no shape is given.
    pub fn new(shapes: impl IntoIterator<Item = InferenceShape>) -> Result<Self, EncoderError> {
        let mut shapes: Vec<InferenceShape> = shapes.into_iter().collect();
        shapes.sort_by_key(|shape| (shape.length, shape.rows));
        shapes.dedup();
        if shapes.is_empty() {
            return Err(EncoderError::LoadFailed(
                "no r<rows>_l<length> shape (an asset exported before the fixed-shape export)".to_string(),
            ));
        }
        Ok(Self { shapes })
    }

    /// The ladder an asset's entrypoint names describe; names not of the
    /// export's form are ignored.
    pub fn from_entrypoint_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<Self, EncoderError> {
        Self::new(names.into_iter().filter_map(InferenceShape::from_entrypoint_name))
    }

    /// The ladder the graph files of `artifact` in a directory listing
    /// describe (`<artifact>-r<rows>_l<length>.onnx`); other files ignored.
    pub fn from_graph_file_names<'a>(artifact: &str, names: impl IntoIterator<Item = &'a str>) -> Result<Self, EncoderError> {
        Self::new(names.into_iter().filter_map(|name| InferenceShape::from_graph_file_name(artifact, name)))
    }
}
