use super::*;

impl Word { pub(super) fn mean(&self)->f64 {self.probabilities.iter().sum::<f64>() / self.probabilities.len() as f64} }
