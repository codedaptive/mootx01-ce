use crate::bias::MAX_PREFERENCE_ROOMS;
use crate::preference_producer::PreferenceRecord;

pub fn preference_cap_records(mut records: Vec<PreferenceRecord>) -> Vec<PreferenceRecord> {
    if records.len() <= MAX_PREFERENCE_ROOMS {
        return records;
    }
    records.sort_by(|a, b| {
        let sa = a.endorsements.saturating_add(a.dismissals);
        let sb = b.endorsements.saturating_add(b.dismissals);
        sb.cmp(&sa).then_with(|| a.label.cmp(&b.label))
    });
    records.truncate(MAX_PREFERENCE_ROOMS);
    records.sort_by(|a, b| a.label.cmp(&b.label));
    records
}
