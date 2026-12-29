use super::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Ordering
    // -----------------------------------------------------------------

    fn tied_bodies(
        drawers: &[Drawer],
        store: &dyn DrawerStore,
    ) -> Result<BTreeMap<String, String>, LocusKitError> {
        let mut time_counts = BTreeMap::new();
        for drawer in drawers {
            *time_counts.entry(drawer.event_time).or_insert(0usize) += 1;
        }
        let ids: Vec<&str> = drawers.iter()
            .filter(|d| d.content.is_empty() && time_counts.get(&d.event_time).is_some_and(|n| *n > 1))
            .map(|d| d.id.as_str())
            .collect();
        let mut bodies = BTreeMap::new();
        if ids.is_empty() {
            return Ok(bodies);
        }
        for row in store.get_drawers(&ids)? {
            // Exact stored id text is the key; the first returned duplicate wins.
            bodies.entry(row.id).or_insert(row.content);
        }
        Ok(bodies)
    }

    pub(super) fn sort(
        mut drawers: Vec<Drawer>,
        ordering: Ordering,
        node_names: &BTreeMap<String, (String, String)>,
        store: &dyn DrawerStore,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        // Time ties use content before id: content matches across estate builds,
        // while ids are minted per build. All three keys follow the direction.
        // Event time is the only clock recall orders by; saved time belongs to the audit log.
        // Tied rows holding empty content use a batched body read as a sort key;
        // if a row is absent from the read, its held content remains the key.
        // These bodies are sort keys only; returned content is unchanged.
        // String::cmp orders UTF-8 bytes, matching Swift for every text key.
        // Room ordering uses the display name, then id, both ascending, without body reads.
        match ordering {
            Ordering::ByEventTimeDesc | Ordering::ByEventTimeAsc => {
                let bodies = Self::tied_bodies(&drawers, store)?;
                drawers.sort_by(|a, b| {
                    // Reverse all keys together, so DESC is the exact reverse of ASC.
                    let (a, b) = match ordering {
                        Ordering::ByEventTimeDesc => (b, a),
                        _ => (a, b),
                    };
                    a.event_time
                        .cmp(&b.event_time)
                        .then_with(|| {
                            bodies.get(&a.id).filter(|_| a.content.is_empty()).unwrap_or(&a.content)
                                .cmp(bodies.get(&b.id).filter(|_| b.content.is_empty()).unwrap_or(&b.content))
                        })
                        .then_with(|| a.id.cmp(&b.id))
                });
            }
            Ordering::ByRoomAsc => {
                // room display name resolved from node_names map.
                let empty = String::new();
                drawers.sort_by(|a, b| {
                    let r_a = node_names.get(&a.parent_node_id).map(|n| &n.1).unwrap_or(&empty);
                    let r_b = node_names.get(&b.parent_node_id).map(|n| &n.1).unwrap_or(&empty);
                    r_a.cmp(r_b).then_with(|| a.id.cmp(&b.id))
                });
            }
        }
        Ok(drawers)
    }
}
