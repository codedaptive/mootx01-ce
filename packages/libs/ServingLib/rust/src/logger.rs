pub trait Logger: Send + Sync {
    fn log(&self, line: &str);
}
