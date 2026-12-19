use std::fs::File;
use std::io::PipeWriter;

/// The process's standard error, which a pipe's writer has replaced, and the
/// original, which it puts back.
pub(crate) struct RedirectedStandardError {
    /// The standard error as it was, or none where the process had none, as
    /// a release on Windows, which opens no console.
    original: Option<File>,
    /// The pipe's writer, which the standard error names on Windows: it stays
    /// open until the original is put back, which closes it.
    #[cfg(windows)]
    pipe_writer: Option<std::os::windows::io::OwnedHandle>,
}

impl RedirectedStandardError {
    /// Puts `pipe_writer` in the place of the standard error, keeping a copy
    /// of the original.
    #[cfg(unix)]
    pub(crate) fn redirect_to(pipe_writer: PipeWriter) -> std::io::Result<RedirectedStandardError> {
        use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

        // SAFETY: `dup` returns a new descriptor, or -1, checked before it is
        // owned.
        let original_descriptor = unsafe { libc::dup(libc::STDERR_FILENO) };
        if original_descriptor < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: the descriptor was just duplicated and nothing else owns it.
        let original = File::from(unsafe { OwnedFd::from_raw_fd(original_descriptor) });
        // SAFETY: both descriptors are open; `dup2` replaces the standard
        // error with the pipe, whose own descriptor then closes as it drops.
        if unsafe { libc::dup2(pipe_writer.as_raw_fd(), libc::STDERR_FILENO) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(RedirectedStandardError { original: Some(original) })
    }

    /// Puts `pipe_writer` in the place of the standard error, keeping a copy
    /// of the original, if there is one. Rust's standard error asks Windows
    /// for its handle at every write, so the pipe takes every write from now
    /// on.
    #[cfg(windows)]
    pub(crate) fn redirect_to(pipe_writer: PipeWriter) -> std::io::Result<RedirectedStandardError> {
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

        use windows_sys::Win32::Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, SetStdHandle};
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        // SAFETY: reads the process's handle of the standard error, which
        // stays the process's.
        let current = unsafe { GetStdHandle(STD_ERROR_HANDLE) };
        let original = if current.is_null() || current == INVALID_HANDLE_VALUE {
            None
        } else {
            let mut duplicate = std::ptr::null_mut();
            // SAFETY: both process handles are the current process's pseudo
            // handle, and the new handle, checked before it is owned, is
            // nobody else's.
            let duplicated = unsafe {
                DuplicateHandle(
                    GetCurrentProcess(),
                    current,
                    GetCurrentProcess(),
                    &mut duplicate,
                    0,
                    0,
                    DUPLICATE_SAME_ACCESS,
                )
            };
            if duplicated == 0 {
                return Err(std::io::Error::last_os_error());
            }
            // SAFETY: the handle was just duplicated and nothing else owns it.
            Some(File::from(unsafe { OwnedHandle::from_raw_handle(duplicate) }))
        };
        let pipe_writer = OwnedHandle::from(pipe_writer);
        // SAFETY: the pipe's writer stays open as long as the standard error
        // names it, until `restore`.
        if unsafe { SetStdHandle(STD_ERROR_HANDLE, pipe_writer.as_raw_handle()) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(RedirectedStandardError { original, pipe_writer: Some(pipe_writer) })
    }

    pub(crate) fn original(&self) -> Option<&File> {
        self.original.as_ref()
    }

    /// Puts the original standard error back, which closes the pipe's last
    /// writer, as the processes started meanwhile were given the original:
    /// its reader then reads its end.
    #[cfg(unix)]
    pub(crate) fn restore(&mut self) {
        use std::os::fd::AsRawFd;

        let Some(original) = &self.original else {
            return;
        };
        // SAFETY: both descriptors are open.
        unsafe { libc::dup2(original.as_raw_fd(), libc::STDERR_FILENO) };
    }

    /// Puts the original standard error back, or none, and closes the pipe's
    /// writer, the last one, as the processes started meanwhile were given
    /// the original: its reader then reads its end.
    #[cfg(windows)]
    pub(crate) fn restore(&mut self) {
        use std::os::windows::io::AsRawHandle;

        use windows_sys::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};

        let original_handle = self.original.as_ref().map_or(std::ptr::null_mut(), |original| original.as_raw_handle());
        // SAFETY: the original stays open, owned by this, for as long as the
        // process runs: the log keeps it.
        unsafe { SetStdHandle(STD_ERROR_HANDLE, original_handle) };
        self.pipe_writer = None;
    }
}
