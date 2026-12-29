use serde::{Deserialize, Serialize};
// profiles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecurityProfile {
    Trusted,
    Restricted,
    Sandbox,
    Benchmark,
}

impl SecurityProfile {
    pub fn all() -> &'static [SecurityProfile] {
        &[
            SecurityProfile::Trusted,
            SecurityProfile::Restricted,
            SecurityProfile::Sandbox,
            SecurityProfile::Benchmark,
        ]
    }

    pub fn id(&self) -> &'static str {
        match self {
            SecurityProfile::Trusted => "trusted",
            SecurityProfile::Restricted => "restricted",
            SecurityProfile::Sandbox => "sandbox",
            SecurityProfile::Benchmark => "benchmark",
        }
    }

    pub fn from_id(id: &str) -> Option<SecurityProfile> {
        match id.trim().to_lowercase().as_str() {
            "trusted" => Some(SecurityProfile::Trusted),
            "restricted" => Some(SecurityProfile::Restricted),
            "sandbox" => Some(SecurityProfile::Sandbox),
            "benchmark" => Some(SecurityProfile::Benchmark),
            _ => None,
        }
    }

    pub fn limits(&self) -> ProfileLimits {
        match self {
            SecurityProfile::Trusted => ProfileLimits {
                memory_limit_mb: 0,
                cpu_limit_percent: 0,
                file_access: FileAccess::Full,
                network: NetworkPolicy::Allowed,
                environment_isolated: false,
                isolate_children: false,
            },
            SecurityProfile::Restricted => ProfileLimits {
                memory_limit_mb: 512,
                cpu_limit_percent: 100,
                file_access: FileAccess::ReadOnlyTemp,
                network: NetworkPolicy::Blocked,
                environment_isolated: true,
                isolate_children: true,
            },
            SecurityProfile::Sandbox => ProfileLimits {
                memory_limit_mb: 256,
                cpu_limit_percent: 100,
                file_access: FileAccess::ReadOnlyTemp,
                network: NetworkPolicy::Blocked,
                environment_isolated: true,
                isolate_children: true,
            },
            SecurityProfile::Benchmark => ProfileLimits {
                memory_limit_mb: 1024,
                cpu_limit_percent: 100,
                file_access: FileAccess::ReadOnlyTemp,
                network: NetworkPolicy::Blocked,
                environment_isolated: true,
                isolate_children: false,
            },
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            SecurityProfile::Trusted => {
                "Zaufany kod: brak ograniczeń. Proces działa z pełnymi uprawnieniami użytkownika."
            }
            SecurityProfile::Restricted => {
                "Ograniczony dostęp: limit pamięci, brak dostępu do sieci, izolowane środowisko procesu."
            }
            SecurityProfile::Sandbox => {
                "Maksymalna dostępna izolacja: niższy limit pamięci, brak sieci, izolacja procesu."
            }
            SecurityProfile::Benchmark => {
                "Profil pomiarowy: kontrolowane warunki, brak sieci, wyższy limit pamięci."
            }
        }
    }

    pub fn warning(&self) -> &'static str {
        match self {
            SecurityProfile::Trusted => {
                "Uwaga: profil zaufany nie zapewnia żadnej izolacji."
            }
            SecurityProfile::Restricted | SecurityProfile::Sandbox | SecurityProfile::Benchmark => {
                "Uwaga: pełna izolacja zależy od systemu. Na Windowsie brak Job Objects — proces działa z uprawnieniami użytkownika."
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileAccess {
    Full,
    ReadOnlyTemp,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkPolicy {
    Allowed,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileLimits {
    pub memory_limit_mb: u64,
    pub cpu_limit_percent: u32,
    pub file_access: FileAccess,
    pub network: NetworkPolicy,
    pub environment_isolated: bool,
    pub isolate_children: bool,
}

impl ProfileLimits {
    pub fn effective_memory_mb(&self, requested_mb: u64) -> u64 {
        match (self.memory_limit_mb, requested_mb) {
            (0, r) => r,
            (p, 0) => p,
            (p, r) => p.min(r),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_profile_ids() {
        for profile in SecurityProfile::all() {
            assert_eq!(SecurityProfile::from_id(profile.id()), Some(*profile));
        }
        assert_eq!(SecurityProfile::from_id("nope"), None);
    }

    #[test]
    fn trusted_profile_has_no_limits() {
        let limits = SecurityProfile::Trusted.limits();
        assert_eq!(limits.memory_limit_mb, 0);
        assert_eq!(limits.network, NetworkPolicy::Allowed);
        assert!(!limits.environment_isolated);
    }

    #[test]
    fn sandbox_profile_blocks_network_and_caps_memory() {
        let limits = SecurityProfile::Sandbox.limits();
        assert_eq!(limits.network, NetworkPolicy::Blocked);
        assert_eq!(limits.effective_memory_mb(1024), 256);
        assert_eq!(limits.effective_memory_mb(128), 128);
    }

    #[test]
    fn every_profile_has_description_and_warning() {
        for profile in SecurityProfile::all() {
            assert!(!profile.description().is_empty());
            assert!(!profile.warning().is_empty());
        }
    }
}
