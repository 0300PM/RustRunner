use std::sync::atomic::{AtomicI64, Ordering};

use tokio::process::Command;

static MEMORY_LIMIT_MB: AtomicI64 = AtomicI64::new(0);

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
    fn unsupported_result_is_explicit() {
        let result = SandboxResult::unsupported("test");
        assert!(!result.applied);
        assert!(result.note.contains("sandbox"));
    }
}
