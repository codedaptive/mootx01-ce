use locus_kit::filter::Filter;

use super::EventWindow;

impl EventWindow {
    /// True when `event_millis` lies inside the window (inclusive both ends).
    pub fn contains(&self, event_millis: i64) -> bool {
        self.start_millis.map_or(true, |s| event_millis >= s)
            && self.end_millis.map_or(true, |e| event_millis <= e)
    }

    /// The frame predicates for this window, in the order the frame applies
    /// them. Empty only for a fully open window, which the door never
    /// produces.
    pub fn filters(&self) -> Vec<Filter> {
        let mut out = Vec::new();
        if let Some(s) = self.start_millis { out.push(Filter::EventAfter(s)); }
        if let Some(e) = self.end_millis { out.push(Filter::EventBefore(e)); }
        out
    }

    /// ANDs the window into an operation's base filter.
    pub fn apply(&self, filter: Filter) -> Filter {
        let extra = self.filters();
        if extra.is_empty() { return filter; }
        let mut all = vec![filter];
        all.extend(extra);
        Filter::All(all)
    }

    /// Narrows a lens's own explicit `(start, end)` window to its overlap
    /// with this one; `None` when the two do not overlap at all.
    pub fn intersect(&self, start: i64, end: i64) -> Option<(i64, i64)> {
        let lower = self.start_millis.map_or(start, |s| s.max(start));
        let upper = self.end_millis.map_or(end, |e| e.min(end));
        (lower <= upper).then_some((lower, upper))
    }
}
