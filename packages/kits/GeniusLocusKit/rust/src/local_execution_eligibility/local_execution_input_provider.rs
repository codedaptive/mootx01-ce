// local_execution_eligibility/local_execution_input_provider.rs — the host callback that supplies
// observations.

use super::LocalExecutionInput;

pub type LocalExecutionInputProvider=std::sync::Arc<dyn Fn()->LocalExecutionInput+Send+Sync>;
