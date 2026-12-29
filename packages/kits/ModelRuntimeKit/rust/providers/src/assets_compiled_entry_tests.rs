// codechi:test rit
use crate::assets_compiled_entry;
use model_runtime_kit::ModelCompiledEntry::{self, InPlace, Missing, None, Unreadable};

#[test]
fn assets_compiled_entry_folds_each_asset_entry() {
    let rows: [(&[ModelCompiledEntry], ModelCompiledEntry); 8] = [
        (&[], None),
        (&[None, None], None),
        (&[InPlace, InPlace], InPlace),
        (&[InPlace, Missing], Missing),
        (&[InPlace, None], Missing),
        (&[Missing, Unreadable, InPlace], Unreadable),
        (&[None, Unreadable], Unreadable),
        (&[Missing], Missing),
    ];
    for (entries, expected) in rows {
        assert_eq!(assets_compiled_entry(entries), expected, "{entries:?}");
    }
}
