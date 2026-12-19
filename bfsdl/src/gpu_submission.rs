//! SDL GPU submission boundary for the environment preview.
//! The pinned Rust binding unwraps UTF-8 when converting SDL failures.
#![allow(unsafe_code)]

use sdl3::{
    gpu::{CommandBuffer, Device},
    sys::{error::SDL_GetError, gpu::*},
};
use std::{ffi::CStr, ptr::NonNull};

fn diagnostic(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(message) => message.to_owned(),
        Err(_) => format!(
            "{} [SDL raw bytes: {}]",
            String::from_utf8_lossy(bytes),
            bytes.escape_ascii()
        ),
    }
}

fn error(operation: &str) -> String {
    // SDL owns this thread-local NUL-terminated string. Copy it before another SDL call.
    let bytes = unsafe { CStr::from_ptr(SDL_GetError()).to_bytes() };
    format!("{operation}: {}", diagnostic(bytes))
}

pub(super) fn limit_frames(device: &Device) -> Result<(), String> {
    // The device remains live and this runs on the window thread.
    unsafe { SDL_SetGPUAllowedFramesInFlight(device.raw(), 1) }
        .then_some(())
        .ok_or_else(|| error("SDL_SetGPUAllowedFramesInFlight"))
}

pub(super) fn cancel(command: CommandBuffer) -> Result<(), String> {
    // Ownership is consumed. Callers have not acquired a swapchain texture.
    unsafe { SDL_CancelGPUCommandBuffer(command.raw()) }
        .then_some(())
        .ok_or_else(|| error("SDL_CancelGPUCommandBuffer"))
}

pub(super) struct Pending<'gpu> {
    device: &'gpu Device,
    fence: NonNull<SDL_GPUFence>,
    finished: bool,
}

impl<'gpu> Pending<'gpu> {
    pub(super) fn submit(device: &'gpu Device, command: CommandBuffer) -> Result<Self, String> {
        // The caller submits on the acquisition thread. SDL consumes the command even on error.
        let fence = unsafe { SDL_SubmitGPUCommandBufferAndAcquireFence(command.raw()) };
        Ok(Self {
            device,
            fence: NonNull::new(fence)
                .ok_or_else(|| error("SDL_SubmitGPUCommandBufferAndAcquireFence"))?,
            finished: false,
        })
    }

    pub(super) fn ready(&mut self) -> bool {
        // This fence belongs to the borrowed device and is live until Drop.
        self.finished = unsafe { SDL_QueryGPUFence(self.device.raw(), self.fence.as_ptr()) };
        self.finished
    }

    pub(super) fn finish(&mut self) -> Result<(), String> {
        if self.finished {
            return Ok(());
        }
        let fence = self.fence.as_ptr();
        // SDL borrows one stack entry for this synchronous wait.
        let result = unsafe { SDL_WaitForGPUFences(self.device.raw(), true, &fence, 1) };
        self.finished = true;
        result
            .then_some(())
            .ok_or_else(|| error("SDL_WaitForGPUFences"))
    }
}

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        if let Err(error) = self.finish() {
            eprintln!("{error}");
        }
        // This is the sole owner of the fence and the device outlives it.
        unsafe { SDL_ReleaseGPUFence(self.device.raw(), self.fence.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::diagnostic;

    #[test]
    fn retains_localized_bytes_and_hresult() {
        let bytes = b"Failed to close command list: m\xe9moire 0x8007000E";
        let message = diagnostic(bytes);
        assert!(message.contains("0x8007000E"));
        assert!(message.contains(r"m\xe9moire"));
        assert_eq!(diagnostic("mémoire".as_bytes()), "mémoire");
    }
}
