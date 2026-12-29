use crate::ChipSlotCount;
use super::{MootAIChild, MootAIHealth, MootAIHosting, MootAIModelChild};

impl MootAIChild {
    pub fn host(&self, change: impl FnOnce(&mut MootAIHosting)) {
        let mut children = self.children();
        change(&mut children.hosting);
        let parts: Vec<(MootAIModelChild, MootAIHosting)> = children.parts.iter()
            .filter_map(|(key, part)| children.by_model.get(key).map(|child| (child.clone(), part.of(&children.hosting))))
            .collect();
        drop(children);
        for (child, hosting) in parts { child.host(|current| *current = hosting); }
    }

    pub fn current_hosting(&self) -> MootAIHosting { self.children().hosting.clone() }

    pub fn health(&self) -> Option<MootAIHealth> {
        let answers: Vec<MootAIHealth> = self.every_child().iter().filter_map(MootAIModelChild::health).collect();
        if answers.is_empty() { return None; }
        let slots = answers.iter().filter_map(|answer| answer.slots).reduce(|sum, slots| ChipSlotCount {
            neural_engine: sum.neural_engine.saturating_add(slots.neural_engine), gpu: sum.gpu.saturating_add(slots.gpu),
            cpu: sum.cpu.saturating_add(slots.cpu) });
        let resident_bytes = answers.iter().filter_map(|answer| answer.resident_bytes).reduce(|sum, bytes| sum + bytes);
        let mut load_states: Vec<_> = answers.into_iter().flat_map(|answer| answer.load_states).collect();
        load_states.sort_by(|left, right| left.model.cmp(&right.model));
        Some(MootAIHealth { slots, load_states, resident_bytes })
    }

    pub fn add_memory_owner(&self, owner: &str) { self.child_for(owner, None, None).add_memory_owner(owner); }

    pub fn remove_memory_owner(&self, owner: &str) {
        if let Some(child) = self.model_child(owner) { child.remove_memory_owner(owner); }
    }

    pub fn resident_bytes(&self, owner: &str) -> Option<i64> { self.model_child(owner)?.resident_bytes(owner) }
}
