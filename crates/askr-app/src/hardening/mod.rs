//! Safe process hardening: disables core dumps and `ptrace` attachment via `rustix`.

use rustix::process::{DumpableBehavior, Resource, Rlimit, set_dumpable_behavior, setrlimit};

use crate::error::AppError;

#[cfg(test)]
mod tests;

/// Prevent core dumps (`RLIMIT_CORE = 0`) and non-privileged `ptrace` attachment
/// (`PR_SET_DUMPABLE = 0`) so secrets held in memory cannot be dumped to disk.
///
/// # Errors
///
/// Returns [`AppError::Hardening`] if either syscall fails.
pub fn forbid_dumps() -> Result<(), AppError> {
    set_dumpable_behavior(DumpableBehavior::NotDumpable).map_err(|err| AppError::Hardening {
        step: "PR_SET_DUMPABLE",
        source: std::io::Error::from(err),
    })?;
    setrlimit(
        Resource::Core,
        Rlimit {
            current: Some(0),
            maximum: Some(0),
        },
    )
    .map_err(|err| AppError::Hardening {
        step: "RLIMIT_CORE",
        source: std::io::Error::from(err),
    })?;
    tracing::debug!("disabled core dumps and ptrace attachment");
    Ok(())
}
