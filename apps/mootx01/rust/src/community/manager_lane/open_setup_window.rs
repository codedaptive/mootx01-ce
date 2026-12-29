//! `ManagerLaneGate::open_setup_window`: opens the gate's setup window. The
//! code is held in memory only; nothing here logs or writes it.

use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::setup_code_alphabet::SETUP_CODE_ALPHABET;
use super::setup_code_length::SETUP_CODE_LENGTH;
use super::setup_window::SetupWindow;

impl ManagerLaneGate {
    /// Opens a setup window, replacing any open one, and returns its code:
    /// `SETUP_CODE_LENGTH` characters, each `SETUP_CODE_ALPHABET[byte % 32]`
    /// of one random byte. A short draw refuses `Unavailable` and leaves any
    /// open window as it was.
    pub fn open_setup_window(&self) -> Result<String, ManagerLaneRefusal> {
        let alphabet = SETUP_CODE_ALPHABET.as_bytes();
        let code: String = self
            .draw(SETUP_CODE_LENGTH)?
            .iter()
            .map(|&byte| char::from(alphabet[usize::from(byte) % alphabet.len()]))
            .collect();
        self.lock().window = Some(SetupWindow { code: code.clone(), opened_at: (self.clock)(), wrong_codes: 0 });
        Ok(code)
    }
}

#[cfg(test)] #[path = "open_setup_window_tests.rs"] mod tests;
