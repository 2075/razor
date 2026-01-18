use crate::app::ServiceItem;
use crate::core::definitions::services::get_available_services;
use crate::system::SystemInfo;
use anyhow::{Context, Result};
use std::process::Command;

pub struct ServiceManager {
    system_info: SystemInfo,
}

impl ServiceManager {
    pub fn new(system_info: SystemInfo) -> Self {
        Self { system_info }
    }

    pub fn list_services(&self) -> Result<Vec<ServiceItem>> {
        let available = get_available_services(&self.system_info);
        let running_services = self.get_running_services()?;
        
        let mut items = Vec::new();

        for def in available {
            let running = running_services.contains(&def.label.to_string());
            let can_modify = def.can_modify(&self.system_info) && self.system_info.is_root();
            
            items.push(ServiceItem {
                label: def.label.to_string(),
                description: def.description.to_string(),
                running,
                enabled: running, // Simplified - would need to check actual enabled state
                min_version: format!("{}.{}", def.min_version.0, def.min_version.1),
                sip_protected: def.sip_protected,
                can_modify,
            });
        }

        Ok(items)
    }

    fn get_running_services(&self) -> Result<Vec<String>> {
        let output = if self.system_info.capabilities.launchctl_modern {
            Command::new("launchctl")
                .arg("list")
                .output()
                .context("Failed to execute launchctl list")?
        } else {
            Command::new("launchctl")
                .arg("list")
                .output()
                .context("Failed to execute launchctl list")?
        };

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut services = Vec::new();

        for line in stdout.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                services.push(parts[2].to_string());
            }
        }

        Ok(services)
    }

    pub fn enable_service(&self, label: &str) -> Result<()> {
        if self.system_info.capabilities.launchctl_modern {
            self.enable_service_modern(label)
        } else {
            self.enable_service_legacy(label)
        }
    }

    pub fn disable_service(&self, label: &str) -> Result<()> {
        if self.system_info.capabilities.launchctl_modern {
            self.disable_service_modern(label)
        } else {
            self.disable_service_legacy(label)
        }
    }

    fn enable_service_modern(&self, label: &str) -> Result<()> {
        let domain = if label.starts_with("com.apple.") {
            "system"
        } else {
            "gui/501" // User domain
        };

        let target = format!("{}/{}", domain, label);
        
        Command::new("launchctl")
            .arg("bootstrap")
            .arg(&target)
            .output()
            .context("Failed to enable service")?;

        Ok(())
    }

    fn disable_service_modern(&self, label: &str) -> Result<()> {
        let domain = if label.starts_with("com.apple.") {
            "system"
        } else {
            "gui/501"
        };

        let target = format!("{}/{}", domain, label);
        
        Command::new("launchctl")
            .arg("bootout")
            .arg(&target)
            .output()
            .context("Failed to disable service")?;

        Ok(())
    }

    fn enable_service_legacy(&self, label: &str) -> Result<()> {
        let plist_path = self.find_plist(label)?;
        
        Command::new("launchctl")
            .arg("load")
            .arg(&plist_path)
            .output()
            .context("Failed to enable service")?;

        Ok(())
    }

    fn disable_service_legacy(&self, label: &str) -> Result<()> {
        let plist_path = self.find_plist(label)?;
        
        Command::new("launchctl")
            .arg("unload")
            .arg(&plist_path)
            .output()
            .context("Failed to disable service")?;

        Ok(())
    }

    fn find_plist(&self, label: &str) -> Result<String> {
        let search_paths = vec![
            "/System/Library/LaunchDaemons",
            "/Library/LaunchDaemons",
            "/System/Library/LaunchAgents",
            "/Library/LaunchAgents",
        ];

        if let Ok(home) = std::env::var("HOME") {
            let user_agents = format!("{}/Library/LaunchAgents", home);
            let all_paths: Vec<&str> = search_paths.iter().copied().chain(std::iter::once(user_agents.as_str())).collect();
            for path in all_paths {
                let plist_path = format!("{}/{}.plist", path, label);
                if std::path::Path::new(&plist_path).exists() {
                    return Ok(plist_path);
                }
            }
        }

        anyhow::bail!("Could not find plist for {}", label)
    }

    pub fn get_service_status(&self, label: &str) -> Result<bool> {
        let output = Command::new("launchctl")
            .arg("list")
            .arg(label)
            .output()
            .context("Failed to get service status")?;

        Ok(output.status.success())
    }
}
