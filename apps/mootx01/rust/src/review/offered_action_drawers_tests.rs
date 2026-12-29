// codechi:test zit
use super::offered_action_drawers;
use crate::review::DrawerInput;

fn input(id: &str, tombstoned: bool, added_by: &str) -> DrawerInput {
    DrawerInput {
        id: id.into(),
        subject: None,
        content: "content".into(),
        filed_at: "2026-08-23T08:00:00.000Z".into(),
        tombstoned_at: tombstoned.then(|| "2026-08-23T09:00:00.000Z".into()),
        added_by: Some(added_by.into()),
    }
}

#[test]
fn offers_the_first_twenty_active_drawers_by_id() {
    let mut drawers: Vec<DrawerInput> = (1..=21).rev().map(|i| input(&format!("drawer-{i:02}"), false, "user")).collect();
    drawers.push(input("drawer-00", true, "user"));
    drawers.push(input("drawer-00-system", false, "system:test"));
    let ids: Vec<&str> = offered_action_drawers(&drawers).iter().map(|d| d.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "drawer-01", "drawer-02", "drawer-03", "drawer-04", "drawer-05", "drawer-06", "drawer-07",
            "drawer-08", "drawer-09", "drawer-10", "drawer-11", "drawer-12", "drawer-13", "drawer-14",
            "drawer-15", "drawer-16", "drawer-17", "drawer-18", "drawer-19", "drawer-20",
        ]
    );
}

#[test]
fn a_drawer_with_no_origin_is_offered() {
    let mut drawer = input("only", false, "");
    drawer.added_by = None;
    let drawers = [drawer];
    let ids: Vec<&str> = offered_action_drawers(&drawers).iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["only"]);
}
