use corpus_kit::encoder::EncoderError;

pub(super) enum Outcome<T> {
    Answered(Result<T, EncoderError>),
    Overran,
}
