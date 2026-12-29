use super::*;

impl RetractionHub {
    pub(super) fn register(&mut self, output: Sender<TableChange>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.ever_subscribed = true;
        // The receiver cannot be dropped before observe returns it. Flush under
        // the hub lock, before the upstream worker starts, to preserve order.
        for change in self.held.drain(..) {
            let _ = output.send(change);
        }
        self.outputs.insert(id, output);
        id
    }

    pub(super) fn emit(&mut self, table: &str, row_key: Uuid) -> Result<(), SensitivityRetractionError> {
        let change = tombstone(table, row_key);
        if !self.ever_subscribed {
            self.held.push(change);
            return Ok(());
        }
        self.outputs.retain(|_, output| output.send(change.clone()).is_ok());
        if self.outputs.is_empty() {
            return Err(SensitivityRetractionError::StreamTerminated { table: table.to_string(), row_key });
        }
        Ok(())
    }
}
