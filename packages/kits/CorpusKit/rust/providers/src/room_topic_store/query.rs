//! `RoomTopicStore::query`.

use corpus_kit::tokenizer::default_keyword_tokens;
use std::collections::{HashMap, HashSet};

use super::topic_basis_needs_rebuild::topic_basis_needs_rebuild;
use super::topic_live_documents::topic_live_documents;
use super::{RoomTopicChest, RoomTopicDocument, RoomTopicLabel, RoomTopicRead, RoomTopicStore};

impl RoomTopicStore {
    pub fn query(&self, room_id: &str, query: &str, limit: usize,
        current_documents: &[RoomTopicDocument], allowed_source_ids: Option<&HashSet<String>>)
        -> Result<Option<RoomTopicRead>, String> {
        let model = Self::model_id(room_id)?;
        let generation = self.serving(&model)?;
        let Some((payload, digest)) = self.load(&model, generation)? else { return Ok(None); };
        if topic_basis_needs_rebuild(&payload.members, &topic_live_documents(current_documents)) { return Ok(None); }
        let mut terms: HashMap<String, f32> = HashMap::new();
        for term in default_keyword_tokens(query) { *terms.entry(term).or_insert(0.0) += 1.0; }
        let q: Vec<f32> = payload.vocabulary.iter().map(|t| *terms.get(t).unwrap_or(&0.0)).collect();
        let rank = payload.terms_by_topic.len();
        let mut projection = vec![if q.iter().any(|&x| x > 0.0) { 1.0 } else { 0.0 }; rank];
        if projection[0] > 0.0 { for _ in 0..50 {
            let reconstruction: Vec<f32> = (0..q.len()).map(|t| (0..rank)
                .map(|k| projection[k] * payload.terms_by_topic[k][t]).sum()).collect();
            for k in 0..rank {
                let numerator: f32 = (0..q.len()).map(|t| payload.terms_by_topic[k][t] * q[t]).sum();
                let denominator: f32 = 1e-9 + (0..q.len()).map(|t| payload.terms_by_topic[k][t] * reconstruction[t]).sum::<f32>();
                projection[k] *= numerator / denominator;
            }
        }}
        let cosine = |a: &[f32], b: &[f32]| -> f64 {
            let dot: f64 = a.iter().zip(b).map(|(x,y)| (*x * *y) as f64).sum();
            let an: f64 = a.iter().map(|x| (*x * *x) as f64).sum::<f64>().sqrt();
            let bn: f64 = b.iter().map(|x| (*x * *x) as f64).sum::<f64>().sqrt();
            if an > 0.0 && bn > 0.0 { dot / (an * bn) } else { 0.0 }
        };
        let mut chests: Vec<RoomTopicChest> = payload.chests.iter().filter(|chest|
            allowed_source_ids.map_or(true, |ids| chest.members.iter().all(|id| ids.contains(id))))
            .map(|chest| RoomTopicChest { chest_id: chest.id.clone(),
                score: cosine(&projection, &chest.vector), source_ids: chest.members.clone(),
                strongest_topic: chest.vector.iter().enumerate().max_by(|a,b| a.1.total_cmp(b.1))
                    .map(|(index,_)| index).unwrap_or(0) }).collect();
        chests.sort_by(|a,b| b.score.total_cmp(&a.score).then(a.chest_id.cmp(&b.chest_id)));
        chests.truncate(limit);
        let topics = (0..rank).map(|k| {
            let max_weight = payload.terms_by_topic[k].iter().copied().fold(0.0_f32, f32::max);
            let mut indexes: Vec<usize> = (0..payload.vocabulary.len())
                .filter(|&i| payload.terms_by_topic[k][i] > 0.0 &&
                    payload.terms_by_topic[k][i] >= max_weight * 0.1).collect();
            if indexes.is_empty() && !payload.vocabulary.is_empty() { indexes.push(0); }
            indexes.sort_by(|&a,&b| payload.terms_by_topic[k][b].total_cmp(&payload.terms_by_topic[k][a])
                .then(payload.vocabulary[a].cmp(&payload.vocabulary[b])));
            RoomTopicLabel { index: k, labels: indexes.into_iter().take(5)
                .map(|i| payload.vocabulary[i].clone()).collect() }
        }).collect();
        if self.serving(&model)? != generation { return Err("room topic generation mismatch".into()); }
        Ok(Some(RoomTopicRead { generation: digest, model_id: model, rank, topics, chests }))
    }
}
