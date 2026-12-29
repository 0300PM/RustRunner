use std::sync::atomic::{AtomicI64, Ordering};

use tokio::process::Command;

use crate::security::profile::SecurityProfile;

static MEMORY_LIMIT_MB: AtomicI64 = AtomicI64::new(0);
#[cfg(test)]
static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
fn lock_tests() -> std::sync::MutexGuard<'static, ()> {
    TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Debug, Clone)]
pub struct SandboxResult {
    pub applied: bool,
    pub note: String,
}

impl SandboxResult {
    pub fn unsupported(reason: &str) -> Self {
        Self {
            applied: false,
            note: format!(
                "Brak pełnej izolacji na tym systemie: {reason}. Proces działa z uprawnieniami użytkownika — nie jest to bezpieczny sandbox."
            ),
        }
    }
}

pub fn apply(command: &mut Command, memory_limit_mb: u64) -> SandboxResult {
    MEMORY_LIMIT_MB.store(memory_limit_mb as i64, Ordering::SeqCst);
    platform::apply(command, memory_limit_mb)
}

pub fn apply_profile(
    command: &mut Command,
    profile: SecurityProfile,
    requested_memory_mb: u64,
) -> SandboxResult {
    let limits = profile.limits();
    let memory = limits.effective_memory_mb(requested_memory_mb);
    MEMORY_LIMIT_MB.store(memory as i64, Ordering::SeqCst);
    if limits.environment_isolated {
        for key in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"] {
            command.env_remove(key);
        }
        command.env("RUSTRUNNER_SANDBOX", profile.id());
    }
    let mut result = platform::apply(command, memory);
    if limits.network == crate::security::profile::NetworkPolicy::Blocked
        && !result.note.contains("sieć")
    {
        result.note = format!(
            "{}; sieć: zablokowana politycznie (brak wymuszenia na poziomie OS)",
            result.note
        );
    }
    if !result.applied {
        result.note = format!("{} {}", profile.warning(), result.note);
    }
    result
}

pub fn current_memory_limit_mb() -> u64 {
    MEMORY_LIMIT_MB.load(Ordering::SeqCst).max(0) as u64
}

#[cfg(windows)]
mod platform {
    use super::SandboxResult;
    use tokio::process::Command;

    pub fn apply(_command: &mut Command, _memory_limit_mb: u64) -> SandboxResult {
        SandboxResult::unsupported(
            "Job Objects są dostępne tylko przez API Win32, a proces potomny nie jest jeszcze objęty ograniczeniami",
        )
    }
}

#[cfg(unix)]
mod platform {
    use super::SandboxResult;
    use std::os::unix::process::CommandExt;
    use tokio::process::Command;

    pub fn apply(command: &mut Command, memory_limit_mb: u64) -> SandboxResult {
        let limit = memory_limit_mb;
        unsafe {
            command.pre_exec(move || {
                if limit > 0 {
                    let bytes = limit.saturating_mul(1024 * 1024);
                    let rlimit = libc::rlimit {
                        rlim_cur: bytes as libc::rlim_t,
                        rlim_max: bytes as libc::rlim_t,
                    };
                    libc::setrlimit(libc::RLIMIT_AS, &rlimit);
                }
                Ok(())
            });
        }
        SandboxResult {
            applied: true,
            note: format!("Nałożono limit pamięci RLIMIT_AS = {limit} MB"),
        }
    }
}

#[cfg(not(any(windows, unix)))]
mod platform {
    use super::SandboxResult;
    use tokio::process::Command;

    pub fn apply(_command: &mut Command, _memory_limit_mb: u64) -> SandboxResult {
        SandboxResult::unsupported("system nie jest obsługiwany przez moduł sandbox")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_sets_memory_and_note() {
        let _guard = lock_tests();
        let mut command = Command::new("echo");
        let result = apply_profile(&mut command, SecurityProfile::Sandbox, 1024);
        assert_eq!(current_memory_limit_mb(), 256);
        assert!(result.note.contains("sieć"));
    }

    #[test]
    fn trusted_profile_has_no_effective_limit() {
        let _guard = lock_tests();
        let mut command = Command::new("echo");
        let result = apply_profile(&mut command, SecurityProfile::Trusted, 64);
        assert_eq!(current_memory_limit_mb(), 64);
        assert!(!result.note.contains("zablokowana"));
    }

    #[test]
    fn unsupported_result_is_explicit() {
        let _guard = lock_tests();
        let result = SandboxResult::unsupported("test");
        assert!(!result.applied);
        assert!(result.note.contains("sandbox"));
    }
}
