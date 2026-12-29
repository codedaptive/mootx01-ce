//! `ShadowContext`: `Drop`, which clears the thread's shadow-context flag. A
//! child module so it reaches the private `ShadowContext` and `SHADOW_CONTEXT`.

use super::{ShadowContext, SHADOW_CONTEXT};

impl Drop for ShadowContext {
    fn drop(&mut self) { SHADOW_CONTEXT.set(false); }
}
