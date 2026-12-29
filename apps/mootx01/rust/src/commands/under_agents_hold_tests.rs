// codechi:test zit
use std::process::ExitCode;

use crate::exit;

use super::under_agents_hold;

/// Place and converge run inside the hold: a hold that stops the daemon
/// runs the body held and restarts once after it; a refused stop runs no
/// body, restarts once and fails; no hold runs the body unheld and
/// touches no service. The hold's stop and restart are fake closures.
#[test]
fn under_agents_hold_runs_the_body_inside_the_hold() {
    use super::super::upgrade_agents_hold::UpgradeAgentsHold;
    use std::rc::Rc;
    use std::cell::RefCell;
    // (a hold exists, its stop succeeds, the expected timeline, the expected exit)
    let rows: [(bool, bool, &[&str], u8); 3] = [
        (true, true, &["stop", "body held", "restart"], exit::OK),
        (true, false, &["stop", "restart"], exit::FAILURE),
        (false, true, &["body unheld"], exit::OK),
    ];
    for (has_hold, stops, expected, code) in rows {
        let timeline = Rc::new(RefCell::new(Vec::<&str>::new()));
        let hold = has_hold.then(|| {
            let (stop, restart) = (timeline.clone(), timeline.clone());
            UpgradeAgentsHold {
                label: "fixture.daemon".into(),
                stop_daemon: Box::new(move || { stop.borrow_mut().push("stop"); stops }),
                restart: Box::new(move || restart.borrow_mut().push("restart")),
            }
        });
        let out = under_agents_hold(hold, |held| {
            timeline.borrow_mut().push(if held { "body held" } else { "body unheld" });
            ExitCode::from(exit::OK)
        });
        assert_eq!(*timeline.borrow(), expected, "hold {has_hold}, stops {stops}");
        assert_eq!(out, ExitCode::from(code), "hold {has_hold}, stops {stops}");
    }
}
