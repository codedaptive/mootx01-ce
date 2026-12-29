use std::fmt;
use super::LoraRefusal;

impl fmt::Display for LoraRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedBaseManifest { reason } => write!(f, "base manifest is malformed: {reason}"),
            Self::MissingAdapterId { package } => write!(f, "adapter package {package} has no adapter_id"),
            Self::MalformedManifest { adapter, reason } => write!(f, "adapter {adapter} manifest is malformed: {reason}"),
            Self::BaseChecksumMismatch { adapter, expected, found } =>
                write!(f, "adapter {adapter} was trained on base {found}; the resident base is {expected}"),
            Self::ProjectionListMismatch { adapter, expected, found } =>
                write!(f, "adapter {adapter} lists projections {found:?}; the base lists {expected:?}"),
            Self::TensorNamesMismatch { adapter, missing, unexpected } =>
                write!(f, "adapter {adapter} tensor names differ: missing {missing:?}, unexpected {unexpected:?}"),
            Self::ShapeMismatch { adapter, tensor, expected, found } =>
                write!(f, "adapter {adapter} tensor {tensor} has shape {found:?}; expected {expected:?}"),
            Self::UnsupportedDType { adapter, tensor, dtype } =>
                write!(f, "adapter {adapter} tensor {tensor} has unsupported element type {dtype}"),
            Self::RankMismatch { adapter, tensor, rank } =>
                write!(f, "adapter {adapter} tensor {tensor} does not have rank {rank}"),
            Self::TensorSizeMismatch { adapter, tensor } =>
                write!(f, "adapter {adapter} tensor {tensor} byte size does not match its shape"),
            Self::MalformedTensorFile { adapter, reason } =>
                write!(f, "adapter {adapter} tensor file is malformed: {reason}"),
            Self::AdapterNotInstalled { adapter } => write!(f, "adapter {adapter} is not installed"),
            Self::NoAdapter { request_id } => write!(f, "request {request_id} names no adapter"),
            Self::ResourceDenied { adapter } => write!(f, "adapter {adapter} does not fit the memory budget"),
            Self::AdapterInputInStep { input } =>
                write!(f, "step input {input} is an adapter input; the resident base binds it"),
        }
    }
}

impl std::error::Error for LoraRefusal {}
