use std::collections::BTreeSet;
use std::time::Duration;
use crate::protocol::WorkerResponse;
use crate::ModelLoadStatus;
use super::{checked, Ending, MootAIModelChild, MootAIFailure, Outcome};

type Settled = Option<Result<(WorkerResponse, u64), MootAIFailure>>;

impl MootAIModelChild {
    pub(super) fn settled(&self, outcome: Outcome, serial: u64, model: Option<&str>, deaths: &mut u32,
                          restarted_for: &mut BTreeSet<String>) -> Settled {
        match outcome {
            Outcome::Answered(response) => self.answered(response, serial, model, restarted_for),
            Outcome::Died(_, Some(true)) if model.is_some() => None,
            Outcome::Died(reason, Some(false)) if model.is_some() =>
                Some(Err(MootAIFailure::InferenceFailed(format!("mootai child died on its last unit (cpu): {reason}")))),
            Outcome::Died(reason, _) => {
                *deaths += 1;
                (*deaths >= Self::ATTEMPTS).then(|| Err(MootAIFailure::InferenceFailed(
                    format!("mootai child died twice on one request: {reason}"))))
            }
            Outcome::ProtocolFault(reason) =>
                Some(Err(MootAIFailure::MalformedResponse(format!("mootai answered out of protocol: {reason}")))),
        }
    }

    fn answered(&self, response: WorkerResponse, serial: u64, model: Option<&str>, restarted_for: &mut BTreeSet<String>)
        -> Settled {
        if response.error_code.as_deref() == Some("dead") {
            let mut st = self.lock();
            self.child_ended(&mut st, serial, &format!("mootai: {} was marked dead in its child", self.shared.model),
                None, Ending::Watchdog);
            self.release(st);
            return Some(Err(MootAIFailure::InferenceFailed(response.error.unwrap_or_default())));
        }
        self.move_up_when_due(&response, model);
        match response.error_code.as_deref() {
            Some("noSlot") => {
                let st = self.lock();
                if st.in_flight.is_empty() {
                    self.release(st);
                    std::thread::sleep(Duration::from_millis(50));
                } else {
                    let st = self.wait(st, Self::POLL);
                    self.release(st);
                }
                return None;
            }
            Some("waiting") => {
                let value = model.and_then(|model| response.load_state.iter().flatten()
                    .find(|status| status.model == model)).and_then(ModelLoadStatus::gpu_first_value);
                if let Some(value) = value.filter(|value| restarted_for.insert(value.clone())) {
                    eprintln!("mootai: {} is waiting on the Neural Engine; restarting with --gpu-first {value}",
                        model.unwrap_or_default());
                    let mut st = self.lock();
                    st.gpu_first.insert(value);
                    st.restart_due = true;
                    self.release(st);
                    return None;
                }
            }
            _ => {}
        }
        Some(checked(response).map(|response| (response, serial)))
    }
}
