use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;
use crate::protocol::WorkerRequest;
use crate::RuntimeFailure;
use super::{no_sigpipe, read_frames, spawn_named, watch_idle, write_frames, MootAIChild, MootAIModelChild, MootAIFailure, Running, State};

impl MootAIModelChild {
    pub(super) fn launch(&self, st: &mut State) -> Result<(), MootAIFailure> {
        if st.deaths_in_a_row >= MootAIChild::MAXIMUM_DEATHS_IN_A_ROW {
            if let Some(last_death) = st.last_death {
                // A negative interval (a clock seam moved back) counts as elapsed.
                let elapsed = (self.shared.setup.uptime)() - last_death;
                if (0.0..MootAIChild::COOLDOWN_SECONDS).contains(&elapsed) {
                    return Err(MootAIFailure::Runtime(RuntimeFailure::UnavailableBackend));
                }
            }
        }
        // Rust creates the pipes close-on-exec, so no other child this process spawns holds their ends,
        // and the child's own ends are duplicated onto its 0 and 1.
        let mut child = Command::new(&self.shared.setup.executable)
            .args(&self.shared.setup.arguments_prefix)
            .args(st.hosting.arguments(&st.gpu_first, st.start_unit))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|error| MootAIFailure::Unavailable(format!("start mootai: {error}")))?;
        let process_id = child.id();
        // A failure from here on ends the spawned child through `begin_stop`, as
        // every other end of a child does, and never by waiting for it here: this
        // runs under the state lock, and a child that stays unreaped after its
        // SIGKILL would otherwise hold that lock for as long as it stays stuck.
        // The child counts as pending until it is reaped, so the next start
        // waits for it within the reap deadline and is refused past it.
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            self.begin_stop(st, Arc::new(Mutex::new(child)), process_id, false);
            return Err(MootAIFailure::Unavailable("start mootai: its pipes were not created".into()));
        };
        let pipe_setup = no_sigpipe(&stdin);
        #[cfg(test)]
        let pipe_setup = match &st.launch_fault {
            Some(spawned) => {
                spawned.store(process_id, std::sync::atomic::Ordering::Release);
                Err(std::io::Error::other("injected launch fault"))
            }
            None => pipe_setup,
        };
        if let Err(error) = pipe_setup {
            self.begin_stop(st, Arc::new(Mutex::new(child)), process_id, false);
            return Err(MootAIFailure::Unavailable(format!("start mootai: {error}")));
        }
        st.launches += 1;
        let serial = st.launches;
        let process = Arc::new(Mutex::new(child));
        let (requests, queue) = mpsc::channel::<WorkerRequest>();
        let weak = Arc::downgrade(&self.shared);
        let idle = self.shared.setup.limits.idle();
        let started = spawn_named("mootai-write", { let (weak, process) = (weak.clone(), Arc::clone(&process));
                move || write_frames(weak, serial, process, stdin, queue) })
            .and_then(|_| spawn_named("mootai-read", { let (weak, process) = (weak.clone(), Arc::clone(&process));
                move || read_frames(weak, serial, process, stdout) }))
            .and_then(|_| spawn_named("mootai-idle", move || watch_idle(weak, serial, idle)));
        if let Err(error) = started {
            // A thread that started ends when the child it serves is killed or its queue closes.
            self.begin_stop(st, process, process_id, false);
            return Err(MootAIFailure::Unavailable(format!("start mootai: {error}")));
        }
        st.child = Some(Running { serial, process, process_id, requests, answers: 0 });
        st.child_packages.clear();
        st.free.clear();
        st.states.clear();
        st.idle_since = Some(Instant::now());
        Ok(())
    }
}
