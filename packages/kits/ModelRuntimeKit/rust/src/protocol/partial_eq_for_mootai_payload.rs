use super::MootAIPayload;

impl PartialEq for MootAIPayload {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for MootAIPayload {}
