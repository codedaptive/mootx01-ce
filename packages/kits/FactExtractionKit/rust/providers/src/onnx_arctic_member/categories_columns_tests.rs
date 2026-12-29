// codechi:test zit
use super::*;
use crate::ArcticMemberOutputHead;

fn head(name: &str, width: i64, columns: [i64; 2]) -> ArcticMemberOutputHead {
    ArcticMemberOutputHead { name: name.into(), width, columns }
}

fn output(width: i64, heads: Vec<ArcticMemberOutputHead>) -> Option<ArcticMemberOutput> {
    Some(ArcticMemberOutput { name: "logits".into(), width, heads })
}

#[test]
fn categories_columns_reads_the_categories_head() {
    let fa = vec![head("categories", 20, [0, 20]), head("variant__birthday", 4, [20, 24]), head("followup", 3, [45, 48])];
    let rows: [(&str, Option<ArcticMemberOutput>, usize, Option<Range<usize>>); 9] = [
        ("FA logits", output(48, fa), 20, Some(0..20)),
        ("categories after another head", output(10, vec![head("validity", 2, [0, 2]), head("categories", 3, [2, 5])]), 3, Some(2..5)),
        ("no output", None, 20, None),
        ("no categories head", output(48, vec![head("variant__birthday", 4, [20, 24])]), 20, None),
        ("width is not the label count", output(48, vec![head("categories", 19, [0, 19])]), 20, None),
        ("columns span is not the width", output(48, vec![head("categories", 20, [0, 21])]), 20, None),
        ("columns past the output", output(19, vec![head("categories", 20, [0, 20])]), 20, None),
        ("start after end", output(48, vec![head("categories", 20, [20, 0])]), 20, None),
        ("negative start", output(48, vec![head("categories", 20, [-1, 19])]), 20, None),
    ];
    for (case, output, labels, expected) in rows {
        let expected = expected.ok_or_else(|| "invalid Arctic finder member".to_string());
        assert_eq!(categories_columns(output.as_ref(), labels), expected, "{case}");
    }
}
