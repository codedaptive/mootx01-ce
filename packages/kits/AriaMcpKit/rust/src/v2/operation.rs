//! Typed, data-only v2 operation definitions.
//!
//! A descriptor owns every property that must remain in agreement for one
//! callable operation.  It deliberately contains no runner references: v2
//! dispatch calls typed services directly rather than parsing runner text or
//! JSON output.

mod v2_availability;
mod v2_availability_impl;
mod v2_availability_inputs;
mod v2_availability_inputs_impl;
mod v2_directory_record;
mod v2_directory_record_impl;
mod v2_help_metadata;
mod v2_operation_descriptor;
mod v2_operation_effect;
mod v2_result_projection;
mod v2_tool_annotations;
mod v2_tool_annotations_impl;

pub use v2_availability::V2Availability;
pub use v2_availability_inputs::V2AvailabilityInputs;
pub use v2_directory_record::V2DirectoryRecord;
pub use v2_help_metadata::V2HelpMetadata;
pub use v2_operation_descriptor::V2OperationDescriptor;
pub use v2_operation_effect::V2OperationEffect;
pub use v2_result_projection::V2ResultProjection;
pub use v2_tool_annotations::V2ToolAnnotations;
