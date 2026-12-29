use std::cell::RefCell;
use std::rc::Rc;

pub(crate) struct RecordingBuilder {
    pub(crate) log: Rc<RefCell<Vec<String>>>,
}
