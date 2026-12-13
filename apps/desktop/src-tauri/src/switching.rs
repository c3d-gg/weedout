use super::{Preview, Workspace};
use weedout_application::{Device, Mode, ProcessingCompletion, ProcessingError, ProcessingJob};

#[derive(Default)]
pub(super) enum SwitchState {
    #[default]
    Idle,
    Running,
    Staged(ProcessingCompletion),
    Accepted,
}

impl Workspace {
    // Reserve the request before waiting for the processor. Blocking tasks can start out of order.
    pub fn switch(
        &mut self,
        photo: u32,
        request: u32,
        mode: Mode,
        confirmed: bool,
    ) -> Result<ProcessingJob, ProcessingError> {
        if request <= self.request
            || self.photo_id != photo
            || (!confirmed && self.active().is_some_and(|s| s.has_corrections()))
        {
            return Err(ProcessingError::Obsolete);
        }
        let job = self.start(photo, mode)?;
        self.request = request;
        self.switch_state = SwitchState::Running;
        Ok(job)
    }

    pub fn pending(&self, photo: u32, request: u32) -> bool {
        self.photo_id == photo
            && self.request == request
            && matches!(
                self.switch_state,
                SwitchState::Running | SwitchState::Staged(_)
            )
    }

    // Keep the ticket live (and export blocked) until the editor acknowledges this response.
    pub fn stage(
        &mut self,
        request: u32,
        done: ProcessingCompletion,
    ) -> Result<(), ProcessingError> {
        if self.request != request || !matches!(self.switch_state, SwitchState::Running) {
            return Err(ProcessingError::Obsolete);
        }
        self.active()
            .ok_or(ProcessingError::Obsolete)?
            .check_processing(&done)?;
        self.switch_state = SwitchState::Staged(done);
        Ok(())
    }

    pub fn processing_preview(&self, photo: u32, request: u32) -> Result<Preview, ProcessingError> {
        if !self.pending(photo, request) {
            return Err(ProcessingError::Obsolete);
        }
        let SwitchState::Staged(done) = &self.switch_state else {
            return Err(ProcessingError::Obsolete);
        };
        self.active()
            .ok_or(ProcessingError::Obsolete)?
            .processing_snapshot(done)
            .map(|pixels| Preview(Some(pixels)))
    }

    // Serialize cancellation with commit. A delayed commit cannot install a rejected preview.
    pub fn resolve_switch(&mut self, photo: u32, request: u32) -> bool {
        if self.photo_id != photo || self.request != request {
            return false;
        }
        if matches!(self.switch_state, SwitchState::Accepted) {
            return true;
        }
        if self.pending(photo, request) {
            self.switch_state = SwitchState::Idle;
            if let Some(session) = &mut self.active {
                session.cancel_processing();
            }
        }
        false
    }

    pub fn accept_switch(&mut self, photo: u32, request: u32) -> Result<Preview, ProcessingError> {
        if !self.pending(photo, request) {
            return Err(ProcessingError::Obsolete);
        }
        let SwitchState::Staged(done) = std::mem::take(&mut self.switch_state) else {
            return Err(ProcessingError::Obsolete);
        };
        let preview = self.finish(done)?;
        self.switch_state = SwitchState::Accepted;
        Ok(preview)
    }
}

pub fn label(device: Device) -> String {
    match device {
        Device::TryingCuda => "Trying CUDA…".into(),
        Device::Cuda => "CUDA".into(),
        Device::Cpu => "CPU only".into(),
        Device::CpuFallback(reason) => format!("CPU fallback · {reason}"),
    }
}

pub fn stage_device(stage: &str, device: Device) -> String {
    if device == Device::Cpu && matches!(stage, "Cleanup" | "Alpha Matting") {
        "CPU".into()
    } else {
        label(device)
    }
}
