// predicate: the fenced row predicate for one checkpoint, either key form.

use crate::{JobId, StreamId};
use persistence_kit::{StoragePredicate as P, TypedValue as V};

use super::{checkpoint_key, col};

pub(super) fn predicate(id: &JobId, stream: &StreamId) -> P {
    P::And(vec![
        // Legacy rows keyed by the bare id remain reachable. Their stream and
        // status still fence every read, CAS, and deletion.
        P::Or(vec![
            P::Eq(col("id"), V::Text(checkpoint_key(id, stream))),
            P::Eq(col("id"), V::Text(id.0.clone())),
        ]),
        P::Eq(col("stream_id"), V::Text(stream.0.clone())),
        P::Eq(col("status"), V::Text("checkpoint".into())),
    ])
}
