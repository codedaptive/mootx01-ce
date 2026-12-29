//! `HNSWIndex::link_batch`: linking one bulk-build batch.

use super::*;

impl HNSWIndex {
    /// Link one batch of rows into the graph. Stages 0–3 of `build_bulk`.
    pub(super) fn link_batch(&mut self, batch: Vec<(String, String, Vec<f32>)>, threads: usize) {
        // The frozen graph every PLAN task searches.
        let frozen_ep = self.entry_point;
        let frozen_max = self.max_layer;

        // Stage 0 — ADMIT (sequential, row order).
        let mut members: Vec<(i32, usize)> = Vec::with_capacity(batch.len());
        for (item_id, model_id, vector) in batch {
            let byte_count = vector.len() * 4;
            match self.vector_stride {
                Some(vs) if vs != byte_count => continue,
                Some(_) => {}
                None => self.vector_stride = Some(byte_count),
            }
            let mut bytes = Vec::with_capacity(byte_count);
            for f in &vector {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            let level = self.assign_level();
            let idx = self.nodes.len() as i32;
            self.nodes.push(Node {
                item_id: item_id.clone(),
                model_id,
                vec_hash: super::super::fnv1a64(&bytes),
                neighbours: vec![Vec::new(); level + 1],
                tombstoned: false,
            });
            self.norms.push(vector_norm(&vector));
            self.vectors.extend_from_slice(&vector);
            self.node_index.insert(item_id, idx);
            members.push((idx, level));
        }

        // Stage 1 — PLAN (parallel): each row's forward lists per layer.
        let plans: Vec<Vec<Vec<i32>>> = {
            let this = &*self;
            let members = &members;
            parallel_map(members.len(), threads, |p| {
                this.plan_batch_row(members, p, frozen_ep, frozen_max)
            })
        };

        // Stage 2 — LINK (sequential, row order).
        let mut proposals: Vec<(i32, usize, i32)> = Vec::new();
        for (p, plan) in plans.into_iter().enumerate() {
            let (idx, level) = members[p];
            for (lc, list) in plan.into_iter().enumerate() {
                for &target in &list {
                    proposals.push((target, lc, idx));
                }
                self.nodes[idx as usize].neighbours[lc] = list;
            }
            match self.entry_point {
                None => {
                    self.entry_point = Some(idx);
                    self.max_layer = level;
                }
                Some(_) if level > self.max_layer => {
                    self.entry_point = Some(idx);
                    self.max_layer = level;
                }
                Some(_) => {}
            }
        }

        // Stage 3 — BACK-EDGES (parallel per (target, layer), proposals in
        // row order: sort_by_key is stable, so equal keys keep push order).
        proposals.sort_by_key(|&(target, lc, _)| (target, lc));
        let mut groups: Vec<(usize, usize)> = Vec::new(); // [start, end) into proposals
        let mut start = 0;
        for i in 1..=proposals.len() {
            if i == proposals.len()
                || (proposals[i].0, proposals[i].1) != (proposals[start].0, proposals[start].1)
            {
                groups.push((start, i));
                start = i;
            }
        }
        let updates: Vec<Option<Vec<i32>>> = {
            let this = &*self;
            let proposals = &proposals;
            let groups = &groups;
            parallel_map(groups.len(), threads, |g| {
                let (s, e) = groups[g];
                this.apply_back_edges(&proposals[s..e])
            })
        };
        for ((s, _), update) in groups.into_iter().zip(updates) {
            if let Some(list) = update {
                let (target, lc, _) = proposals[s];
                self.nodes[target as usize].neighbours[lc] = list;
            }
        }
    }
}
