use super::{PalacePump, PalacePumpError};
use crate::mcp_stdio_client::McpStdioClient;
use crate::palace_drift_detector::{self, PalaceLiveTool};

impl PalacePump {
    /// Run the drift gate: `tools/list` → parse → diff against the expected
    /// manifest. Errors with [`PalacePumpError::DriftDetected`] if the surface
    /// moved. Call before any write (the full [`run`] does so automatically).
    ///
    /// [`run`]: PalacePump::run
    pub fn check_drift(&self, client: &mut McpStdioClient) -> Result<(), PalacePumpError> {
        let tools_json = client.list_tools()?;
        let live = PalaceLiveTool::parse(&tools_json)
            .map_err(|e| PalacePumpError::Mapping(e.to_string()))?;
        let findings = palace_drift_detector::diff(&live, &palace_drift_detector::expected_manifest());
        if !findings.is_empty() {
            return Err(PalacePumpError::DriftDetected(findings));
        }
        Ok(())
    }
}
