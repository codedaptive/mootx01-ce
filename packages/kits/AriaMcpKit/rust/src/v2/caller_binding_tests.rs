// codechi:test zit
use super::V2CallerBinding;
use crate::v2::trusted_user::TrustedUser;

#[test]
fn only_the_issued_user_is_the_user_and_audit_names_are_the_callers() {
    let rows = [
        ("named user string", V2CallerBinding::Named("user".to_owned()), false, "user"),
        ("named host", V2CallerBinding::Named("mootx01".to_owned()), false, "mootx01"),
        ("issued user", V2CallerBinding::User(TrustedUser::issue()), true, "user"),
    ];
    for (row, binding, is_user, audit_name) in rows {
        assert_eq!(binding.is_user(), is_user, "{row}: is_user");
        assert_eq!(binding.audit_name(), audit_name, "{row}: audit_name");
    }
}
