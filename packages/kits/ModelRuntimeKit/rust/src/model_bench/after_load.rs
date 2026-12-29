/// Called once the load succeeded, before the timed items (where the
/// executable starts its stack sample).
pub type AfterLoad<'a> = &'a mut dyn FnMut();
