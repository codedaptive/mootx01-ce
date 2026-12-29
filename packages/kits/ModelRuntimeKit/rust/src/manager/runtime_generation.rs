#[derive(Clone,Debug)]
pub struct RuntimeGeneration { pub bytes:Vec<u8>,pub stop_reason:String,
    pub input_tokens:Option<usize>,pub output_tokens:Option<usize> }
