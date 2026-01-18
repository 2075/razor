use anyhow::{Context, Result};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Architecture {
    ARM64,
    X86_64,
}

impl std::fmt::Display for Architecture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Architecture::ARM64 => write!(f, "arm64"),
            Architecture::X86_64 => write!(f, "x86_64"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub os_version: (u32, u32, u32),
    pub os_name: String,
    pub arch: Architecture,
    pub sip_enabled: bool,
    pub capabilities: Capabilities,
}

#[derive(Debug, Clone)]
pub struct Capabilities {
    pub launchctl_modern: bool,
    pub network_extension_required: bool,
    pub pf_available: bool,
    pub system_services_readonly: bool,
}

impl SystemInfo {
    pub fn detect() -> Result<Self> {
        let os_version = Self::detect_os_version()?;
        let os_name = Self::version_to_codename(&os_version);
        let arch = Self::detect_architecture()?;
        let sip_enabled = Self::detect_sip_status()?;
        let capabilities = Capabilities::from_version(&os_version, sip_enabled);

        Ok(SystemInfo {
            os_version,
            os_name,
            arch,
            sip_enabled,
            capabilities,
        })
    }

    fn detect_os_version() -> Result<(u32, u32, u32)> {
        let output = Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .context("Failed to execute sw_vers")?;

        let version_str = String::from_utf8_lossy(&output.stdout);
        let version_str = version_str.trim();

        let parts: Vec<&str> = version_str.split('.').collect();
        let major = parts.get(0).and_then(|s| s.parse().ok()).unwrap_or(0);
        let minor = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        let patch = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);

        Ok((major, minor, patch))
    }

    fn detect_architecture() -> Result<Architecture> {
        let output = Command::new("uname")
            .arg("-m")
            .output()
            .context("Failed to execute uname")?;

        let arch_str = String::from_utf8_lossy(&output.stdout);
        let arch_str = arch_str.trim();

        match arch_str {
            "arm64" => Ok(Architecture::ARM64),
            "x86_64" => Ok(Architecture::X86_64),
            _ => Ok(Architecture::X86_64), // Default fallback
        }
    }

    fn detect_sip_status() -> Result<bool> {
        let output = Command::new("csrutil")
            .arg("status")
            .output()
            .context("Failed to execute csrutil")?;

        let status_str = String::from_utf8_lossy(&output.stdout);
        
        // "System Integrity Protection status: enabled." or "disabled."
        Ok(status_str.contains("enabled"))
    }

    fn version_to_codename(version: &(u32, u32, u32)) -> String {
        match version.0 {
            15 => "Sequoia".to_string(),
            14 => "Sonoma".to_string(),
            13 => "Ventura".to_string(),
            12 => "Monterey".to_string(),
            11 => "Big Sur".to_string(),
            10 if version.1 == 15 => "Catalina".to_string(),
            10 if version.1 == 14 => "Mojave".to_string(),
            10 if version.1 == 13 => "High Sierra".to_string(),
            _ => "Unknown".to_string(),
        }
    }

    pub fn version_string(&self) -> String {
        format!("{}.{}.{}", self.os_version.0, self.os_version.1, self.os_version.2)
    }

    pub fn short_version_string(&self) -> String {
        format!("{} {}.{}", self.os_name, self.os_version.0, self.os_version.1)
    }

    pub fn is_root(&self) -> bool {
        nix::unistd::Uid::effective().is_root()
    }
}

impl Capabilities {
    fn from_version(version: &(u32, u32, u32), sip_enabled: bool) -> Self {
        let major = version.0;
        
        Capabilities {
            // Modern launchctl syntax introduced in Big Sur (11.0)
            launchctl_modern: major >= 11,
            
            // Network extension framework requirements
            network_extension_required: major >= 13,
            
            // pf firewall available on all supported versions
            pf_available: true,
            
            // SIP protects system services on modern macOS
            system_services_readonly: sip_enabled && major >= 11,
        }
    }
}

pub fn version_meets_minimum(current: &(u32, u32, u32), minimum: (u32, u32)) -> bool {
    if current.0 > minimum.0 {
        return true;
    }
    if current.0 == minimum.0 && current.1 >= minimum.1 {
        return true;
    }
    false
}

pub fn version_within_range(
    current: &(u32, u32, u32),
    min: (u32, u32),
    max: Option<(u32, u32)>,
) -> bool {
    if !version_meets_minimum(current, min) {
        return false;
    }
    
    if let Some(max_ver) = max {
        if current.0 > max_ver.0 {
            return false;
        }
        if current.0 == max_ver.0 && current.1 > max_ver.1 {
            return false;
        }
    }
    
    true
}
