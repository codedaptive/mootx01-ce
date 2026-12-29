// codechi:test zit
use fact_extraction_kit_providers::jev_fact_judge::*;

#[test]
fn the_group_cuts_are_actions_0_89_states_0_76_and_0_75_for_every_other_template() {
    assert_eq!(jev_group("routine"), JevJudgeGroup::Actions);
    assert_eq!(jev_cut(JevJudgeGroup::Actions), 0.89);
    assert_eq!(jev_group("item_state"), JevJudgeGroup::States);
    assert_eq!(jev_cut(JevJudgeGroup::States), 0.76);
    assert_eq!(jev_group("age"), JevJudgeGroup::Fact);
    assert_eq!(jev_group("purchase"), JevJudgeGroup::Fact);
    assert_eq!(jev_cut(JevJudgeGroup::Fact), 0.75);
    assert_eq!((JEV_ACTIONS.len(), JEV_STATES.len()), (5, 6));
}
