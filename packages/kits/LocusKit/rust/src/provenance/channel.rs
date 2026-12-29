/// Channel axis — the system surface the content arrived on.
/// Lives in bits 6–11 of `provenance` (6 bits per cookbook §2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Channel {
    UiTyped = 0,
    UiVoiced = 1,
    McpAgent = 2,
    FileImport = 3,
    ApiGrounding = 4,
    FederationInbound = 5,
    DreamProposal = 6,
    DreamAssociation = 7,
    DreamMiningResult = 8,
    // raws 9–14 reserved per cookbook §2.5
    DeviceSensor = 15,
    ActuatorOutcome = 16,
                       // raws 17–63 reserved
}
