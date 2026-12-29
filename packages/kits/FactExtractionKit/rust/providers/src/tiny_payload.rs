//! The Tiny extractor's payloads on worker protocol 6: its shaped prompt, its
//! refusals, and its answers. ModelRuntimeKit's envelope carries them as
//! opaque JSON (`MootAIPayload`), written here exactly as the fields serialize,
//! so the bytes on the pipe are the ones the Tiny sends
//! (MODELRUNTIMEKIT_INTERFACE § The envelope). Swift twins: `ShapedPrompt`
//! and `MootAIProtocol.Response.success`.

mod shaped_prompt_request;
mod tiny_refusal;
mod extraction_success;
mod extraction_failure;
#[cfg(test)]
mod tests;

pub use shaped_prompt_request::*;
pub use tiny_refusal::*;
pub use extraction_success::*;
pub use extraction_failure::*;
