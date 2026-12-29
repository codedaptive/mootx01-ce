// codechi:test zit
use crate::common::ScratchDir;
use crate::conformance::{count_grouped_fixtures, Factory};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

#[test]
fn sqlite_count_grouped() {
    let dirs: std::rc::Rc<std::cell::RefCell<Vec<ScratchDir>>> = Default::default();
    let made = dirs.clone();
    let factory: Factory = Box::new(move || {
        let scratch = ScratchDir::new("pk_conf");
        let path = scratch.path().join("estate.sqlite");
        made.borrow_mut().push(scratch);
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string_lossy().into_owned(),
                busy_timeout_secs: 5.0,
            },
        );
        Box::new(SqliteStorage::new(config).expect("open sqlite storage")) as Box<dyn Storage>
    });
    count_grouped_fixtures("SQLite", &factory);
}
