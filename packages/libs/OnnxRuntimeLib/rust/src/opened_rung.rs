#[derive(Debug)]
pub struct OpenedRung<S = ort::session::Session> {
    pub session: S,
    pub placement: &'static str,
}
