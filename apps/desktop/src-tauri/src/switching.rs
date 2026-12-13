use super::{Preview, Workspace};
use weedout_application::{Device, Mode, ProcessingCompletion, ProcessingError, ProcessingJob};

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
        self.staged = None;
        Ok(job)
    }

    pub fn pending(&self, photo: u32, request: u32) -> bool {
        self.photo_id == photo && self.request == request && self.active().is_some()
    }

    // Keep the ticket live (and export blocked) until the editor acknowledges this response.
    pub fn stage(
        &mut self,
        request: u32,
        done: ProcessingCompletion,
    ) -> Result<(), ProcessingError> {
        if self.request != request {
            return Err(ProcessingError::Obsolete);
        }
        self.active()
            .ok_or(ProcessingError::Obsolete)?
            .check_processing(&done)?;
        self.staged = Some(done);
        Ok(())
    }

    pub fn accept_switch(&mut self, photo: u32, request: u32) -> Result<Preview, ProcessingError> {
        if !self.pending(photo, request) {
            return Err(ProcessingError::Obsolete);
        }
        let done = self.staged.take().ok_or(ProcessingError::Obsolete)?;
        self.finish(done)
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
