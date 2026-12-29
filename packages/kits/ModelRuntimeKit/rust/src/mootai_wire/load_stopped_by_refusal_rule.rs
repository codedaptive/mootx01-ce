/// The reason a load the engine refusal rule stopped carries
/// (`backend_loader_with_refusal`): LLMLingua's loader gives both of its stops,
/// its engine rung refused and a GPU rung barred after a refusal in this
/// process, as one `ResourceDenied`, so the reason names both. Swift carries
/// the evidence instead (MODELRUNTIMEKIT_SPEC § The model worker program).
pub const LOAD_STOPPED_BY_REFUSAL_RULE: &str =
    "the engine refusal rule stopped this load: the Neural Engine refused it, or refused a model earlier in this process";
