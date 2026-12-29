//! `InferenceShape`: one fixed graph shape, its names and its display.

use std::fmt;

/// One fixed graph shape: `rows` inputs of `length` token positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InferenceShape {
    pub rows: usize,
    pub length: usize,
}

impl InferenceShape {
    /// The shape's entrypoint name, the export's `r<rows>_l<length>`.
    pub fn entrypoint_name(&self) -> String {
        format!("r{}_l{}", self.rows, self.length)
    }

    /// The positions one inference on this shape computes: its buffer size.
    pub fn cells(&self) -> usize {
        self.rows * self.length
    }

    /// The shape an entrypoint name of the export's form denotes, or `None`
    /// for any other name.
    pub fn from_entrypoint_name(name: &str) -> Option<Self> {
        let rest = name.strip_prefix('r')?;
        let (rows, length) = rest.split_once("_l")?;
        let rows: usize = rows.parse().ok()?;
        let length: usize = length.parse().ok()?;
        (rows > 0 && length > 0).then_some(Self { rows, length })
    }

    /// The shape a graph file name denotes: `<artifact>-r<rows>_l<length>.onnx`
    /// for the given artifact, or `None` for any other file.
    pub fn from_graph_file_name(artifact: &str, file_name: &str) -> Option<Self> {
        let stem = file_name.strip_suffix(".onnx")?;
        let name = stem.strip_prefix(artifact)?.strip_prefix('-')?;
        Self::from_entrypoint_name(name)
    }
}

impl fmt::Display for InferenceShape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}×{}", self.rows, self.length)
    }
}
