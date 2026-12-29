use std::sync::Arc;

use crate::server::redact_estate_secret;
use super::EstateHost;

impl EstateHost {
    pub(super) fn launch_matrix_refresh(&mut self) -> Result<(), String> {
        let coord = Arc::clone(&self.estate.coord);
        let handle = self.estate.handle;
        let now_ms = self.config.launch_now_ms;
        let secret = self.config.connection_secret.clone();
        let halt = self.halt.clone();
        #[cfg(feature = "test-seams")]
        let line_sink = self.line_sink.clone();
        let thread = std::thread::Builder::new()
            .name("estate-host-matrix".to_owned())
            .spawn(move || {
                if halt.is_stopped() {
                    return;
                }
                let emit = |line: String| {
                    eprintln!("{line}");
                    #[cfg(feature = "test-seams")]
                    if let Some(sink) = &line_sink {
                        sink(&line);
                    }
                };
                let requested = match coord.lock() {
                    Ok(mut coordinator) => coordinator.request_matrix_refresh(
                        &handle,
                        now_ms,
                        Default::default(),
                        false,
                    ),
                    Err(e) => {
                        emit(format!(
                            "warning: matrix refresh request failed: coordinator lock poisoned: {}",
                            redact_estate_secret(&e.to_string(), secret.as_deref())
                        ));
                        return;
                    }
                };
                emit(match requested {
                    Ok((_, ticket)) => match ticket.wait() {
                        Ok(_) => "derived accelerators rebuilt (background)".to_owned(),
                        Err(e) => format!(
                            "warning: matrix refresh failed: {}",
                            redact_estate_secret(&e.to_string(), secret.as_deref())
                        ),
                    },
                    Err(e) => format!(
                        "warning: matrix refresh request failed: {}",
                        redact_estate_secret(&format!("{e:?}"), secret.as_deref())
                    ),
                });
            })
            .map_err(|error| format!("cannot spawn the matrix launch thread: {error}"))?;
        self.matrix = Some(thread);
        #[cfg(feature = "test-seams")]
        if let Some(probe) = &self.launch_probe {
            probe(&super::launch_step::LaunchStep::MatrixRefreshLaunched);
        }
        Ok(())
    }
}
