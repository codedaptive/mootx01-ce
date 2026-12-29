use super::v2_invalid_argument::V2InvalidArgument;

pub type V2DecodeResult<T> = Result<T, V2InvalidArgument>;
