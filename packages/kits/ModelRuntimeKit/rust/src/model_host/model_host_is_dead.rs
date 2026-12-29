use super::ModelHost;

impl ModelHost {
    pub fn is_dead(&self, model: &str) -> bool {
        let (encoder, scorer) = {
            let state = self.state();
            (state.encoders.get(model).cloned(), state.scorers.get(model).cloned())
        };
        encoder.is_some_and(|encoder| encoder.is_dead()) || scorer.is_some_and(|scorer| scorer.is_dead())
    }
}
