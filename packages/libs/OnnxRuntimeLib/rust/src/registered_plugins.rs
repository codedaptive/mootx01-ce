use std::collections::BTreeSet;
use std::sync::Mutex;

pub(crate) static REGISTERED_PLUGINS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
