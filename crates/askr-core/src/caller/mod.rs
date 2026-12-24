//! Caller authorization policy for the D-Bus keyring prompter.

#[cfg(test)]
mod tests;

/// Default D-Bus caller executables allowed to trigger keyring prompts.
pub const DEFAULT_ALLOWED_CALLERS: &[&str] = &["oo7-daemon", "gnome-keyring-daemon"];

/// Policy deciding whether a D-Bus caller executable is permitted to prompt the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallerPolicy {
    /// Permitted executable basenames (e.g., `oo7-daemon`, `gnome-keyring-daemon`).
    pub allowed_callers: Vec<String>,
    /// When `true`, bypasses executable verification (intended for automated tests only).
    pub allow_any_caller: bool,
}

impl Default for CallerPolicy {
    fn default() -> Self {
        Self {
            allowed_callers: DEFAULT_ALLOWED_CALLERS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            allow_any_caller: false,
        }
    }
}

impl CallerPolicy {
    /// Return whether a caller whose `/proc/<pid>/exe` resolved to `exe_basename` is authorized.
    #[must_use]
    pub fn is_authorized(&self, exe_basename: Option<&str>) -> bool {
        if self.allow_any_caller {
            return true;
        }
        let Some(name) = exe_basename else {
            return false;
        };
        // Linux marks replaced binaries with a trailing " (deleted)" suffix in /proc/<pid>/exe.
        let clean = name.strip_suffix(" (deleted)").unwrap_or(name);
        self.allowed_callers.iter().any(|allowed| allowed == clean)
    }
}
