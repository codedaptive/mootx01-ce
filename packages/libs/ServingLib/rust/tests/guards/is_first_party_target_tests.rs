// codechi:test zit
use serving_lib::is_first_party_target;

use crate::first_party::support::profile::mootx01_profile;

#[test]
fn is_first_party_target_matches_path_segments() {
    let rows = [
        ("/mcp/first-party", true),
        ("/mcp/first-party/session/establish", true),
        ("/mcp/first-party?x=1", true),
        ("/mcp/first-partyX", false),
        ("/mcp", false),
        ("/", false),
    ];
    for (target, expected) in rows {
        assert_eq!(is_first_party_target(target, &mootx01_profile()), expected, "row: {target}");
    }
}
