// codechi:test zit
use std::collections::{BTreeMap, HashMap};

use super::import_plan::ImportPlan;
use crate::note_ir::NoteIR;

#[test]
fn canonical_batch_import_texts_one_entry_per_path() {
    let plan = ImportPlan {
        imports: ["w/r/cafe\u{301}", "w/r/caf\u{e9}"].into_iter().map(|key| {
            NoteIR::with_moot_id(key, vec![], Default::default(), vec![], vec![], "", None, None, None)
        }).collect(),
        ..Default::default()
    };
    let texts = HashMap::from([
        ("w/r/cafe\u{301}.md".to_owned(), "first".to_owned()),
        ("w/r/caf\u{e9}.md".to_owned(), "last".to_owned()),
    ]);
    let actual = plan.import_texts(&texts).into_iter().collect::<BTreeMap<_, _>>();
    assert_eq!(actual, BTreeMap::from([("w/r/cafe\u{301}.md".to_owned(), "last".to_owned())]));
}
