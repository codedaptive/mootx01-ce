use super::*;

/// `special` is the BOS, EOS and PAD ids and `vocabulary` the exclusive id bound
/// of the architecture (`load_placed` chooses both); `names` are the session's
/// inputs in its order.
pub(super) struct LLMLinguaOnnxBackend {pub(super) session:Option<Session>, pub(super) names:Vec<String>, pub(super) output:String,
    pub(super) special:(u32,u32,u32), pub(super) vocabulary:u32, pub(super) form:Form}
