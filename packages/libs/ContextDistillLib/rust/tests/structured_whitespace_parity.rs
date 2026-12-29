//! Python whitespace parity on the public structured and intent atom entry
//! points. Expected values are the frozen Python oracle's output, produced
//! from Tests/ContextDistillLibTests/Oracle/ with `python3 -I`. The blank-line
//! checks follow Python's str.strip() and str.isspace() set, so a line holding
//! only U+0085 or U+001C-001F is blank. These vectors are the Swift
//! StructuredWhitespaceParityTests vectors, reproduced here so both ports are
//! held to the same oracle output.

mod support;

mod blank_lines;
mod fence_marker;
