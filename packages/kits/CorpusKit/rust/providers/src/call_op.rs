
use corpus_kit::encoder::EncoderError;

pub trait CallOp<T>: FnOnce() -> Result<T, EncoderError> + Send + 'static {}
impl<T, F: FnOnce() -> Result<T, EncoderError> + Send + 'static> CallOp<T> for F {}
