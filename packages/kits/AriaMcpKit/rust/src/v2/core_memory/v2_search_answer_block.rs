/// The packaged answer block returned by the GLK results packager.
pub struct V2SearchAnswerBlock {
    /// Answer text (may be empty on the Rust path — no GroundedSynthesis).
    pub text: String,
    /// Packager confidence level name: "confident", "intermediate", or "weak".
    pub confidence: String,
    /// Canonical UUID strings of cited drawers.
    pub citation_ids: Vec<String>,
    /// m1 top-margin signal.
    pub signals_m1: f64,
    /// m2 lane-agreement signal.
    pub signals_m2: f64,
    /// m3 dense-spread signal.
    pub signals_m3: f64,
    /// m4 containment signal.
    pub signals_m4: bool,
}
