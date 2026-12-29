//! Determinism gates for the caller-supplied inputs: the reference-expansion limits
//! (`ReferenceExpansionLimits`, passed to the reducer and to the distiller) and the
//! compressor's clock (`now_millis`). No test here reads the settings directory or
//! the wall clock; every value that affects the output is written in the test.

mod support;

mod clock;
mod limits;
