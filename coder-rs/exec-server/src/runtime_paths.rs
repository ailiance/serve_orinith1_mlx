use std::path::PathBuf;

use coder_utils_absolute_path::AbsolutePathBuf;

/// Runtime paths needed by exec-server child processes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecServerRuntimePaths {
    /// Stable path to the Coder executable used to launch hidden helper modes.
    pub coder_self_exe: AbsolutePathBuf,
    /// Path to the Linux sandbox helper alias used when the platform sandbox
    /// needs to re-enter Coder by argv0.
    pub coder_linux_sandbox_exe: Option<AbsolutePathBuf>,
}

impl ExecServerRuntimePaths {
    pub fn from_optional_paths(
        coder_self_exe: Option<PathBuf>,
        coder_linux_sandbox_exe: Option<PathBuf>,
    ) -> std::io::Result<Self> {
        let coder_self_exe = coder_self_exe.ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Coder executable path is not configured",
            )
        })?;
        Self::new(coder_self_exe, coder_linux_sandbox_exe)
    }

    pub fn new(
        coder_self_exe: PathBuf,
        coder_linux_sandbox_exe: Option<PathBuf>,
    ) -> std::io::Result<Self> {
        Ok(Self {
            coder_self_exe: absolute_path(coder_self_exe)?,
            coder_linux_sandbox_exe: coder_linux_sandbox_exe.map(absolute_path).transpose()?,
        })
    }
}

fn absolute_path(path: PathBuf) -> std::io::Result<AbsolutePathBuf> {
    AbsolutePathBuf::from_absolute_path(path.as_path())
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidInput, err))
}
