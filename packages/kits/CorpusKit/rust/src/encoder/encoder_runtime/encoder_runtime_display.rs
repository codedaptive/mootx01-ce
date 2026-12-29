// encoder_runtime_display.rs: `impl fmt::Display for EncoderRuntime`, the setting's spelling.

use std::fmt;

use super::EncoderRuntime;

impl fmt::Display for EncoderRuntime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
