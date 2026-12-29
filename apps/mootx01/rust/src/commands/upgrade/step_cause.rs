use super::*;

/// Why an estate step failed, with its provenance kept apart:
/// - `Owner`: the error value an owner API returned, kept as the owner returned it,
///   with the text it renders.
/// - `OwnerText`: an owner API that returns an opaque `String` (or `&'static str`),
///   labelled with the owner and function; the erased type is not claimed.
/// - `Refused`: a refusal this CLI decided (a resident that would not stop, a
///   schema it does not upgrade, a check the step makes after an owner call).
#[derive(Debug)]
pub(crate) enum StepCause {
    Owner {
        // Held so the owner's value reaches the CLI boundary as returned (S-134).
        // Production renders `rendered` and never reads the value back; tests
        // read it through `OwnerCause::as_any`. The expectation fails the build
        // once a production reader exists, so it cannot outlive its reason.
        #[cfg_attr(not(test), expect(dead_code, reason = "production presents the cause through `rendered`; tests downcast this value"))]
        cause: Box<dyn OwnerCause>,
        rendered: String,
    },
    /// Some existing owner APIs erase their error before returning it. Label
    /// that boundary rather than claiming to recover the unavailable type.
    OwnerText { owner: &'static str, text: String },
    Refused(StepRefusal),
}

impl StepCause {
    /// Keep the owner value and its Display wording together.
    pub(crate) fn owner_display(cause: impl OwnerCause + std::fmt::Display) -> Self {
        let rendered = cause.to_string();
        Self::Owner { cause: Box::new(cause), rendered }
    }
    /// Keep an owner without Display or Error, using its existing Debug wording.
    pub(crate) fn owner_debug(cause: impl OwnerCause) -> Self {
        let rendered = format!("{cause:?}");
        Self::Owner { cause: Box::new(cause), rendered }
    }
    pub(super) fn owner_text(owner: &'static str, text: String) -> Self { Self::OwnerText { owner, text } }
    pub(super) fn context(mut self, prefix: &str) -> Self {
        match &mut self {
            Self::Owner { rendered, .. } => *rendered = format!("{prefix}: {rendered}"),
            Self::OwnerText { text, .. } => *text = format!("{prefix}: {text}"),
            Self::Refused(_) => {}
        }
        self
    }
    pub(super) fn refused(message: impl Into<String>) -> Self { Self::Refused(StepRefusal::Invariant(message.into())) }
    pub(super) fn rerun_can_clear(&self) -> bool {
        !matches!(self, Self::Refused(
            StepRefusal::EstateNeedsUpgrade { .. } | StepRefusal::PostureRefused(_)
            | StepRefusal::UnsupportedSchema { .. } | StepRefusal::NotAnEstate | StepRefusal::NotOwnedByRunner { .. }
            | StepRefusal::VolumeKeepsNoAccessLists { .. } | StepRefusal::Redirected { .. }
            | StepRefusal::FlatLayoutKeyConflict { .. }))
    }
}

impl std::fmt::Display for StepCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Owner { rendered, .. } => f.write_str(rendered),
            Self::OwnerText { owner, text } => write!(f, "opaque owner text ({owner}): {text}"),
            Self::Refused(reason) => write!(f, "{reason}"),
        }
    }
}
