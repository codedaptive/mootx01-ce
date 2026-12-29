use super::{DiagnosticsLifecycle, DiagnosticsMemory, EstateDiagnosticsSnapshot};

fn public_memory(memory: &DiagnosticsMemory) -> bool {
    memory.lifecycle == DiagnosticsLifecycle::CurrentClusterA && memory.bulk_exportable
}

pub(super) fn public_memories(snapshot: &EstateDiagnosticsSnapshot) -> impl Iterator<Item = &DiagnosticsMemory> {
    snapshot.memories.iter().filter(|memory| public_memory(memory))
}
