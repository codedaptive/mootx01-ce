//! `PreservationPolicy`: what a failed compression returns.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreservationPolicy { Bounded, CompleteSourceOnFailure }
