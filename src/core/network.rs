use crate::app::NetworkConnection;
use crate::system::SystemInfo;
use anyhow::{Context, Result};
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::process::Command;

pub struct NetworkMonitor {
    system_info: SystemInfo,
}

impl NetworkMonitor {
    pub fn new(system_info: SystemInfo) -> Self {
        Self { system_info }
    }

    pub fn list_connections(&self) -> Result<Vec<NetworkConnection>> {
        let output = Command::new("lsof")
            .args(["-i", "-n", "-P"])
            .output()
            .context("Failed to execute lsof")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut connections = Vec::new();

        // Parse lsof output
        // Format: COMMAND PID USER FD TYPE DEVICE SIZE/OFF NODE NAME
        for line in stdout.lines().skip(1) {
            if let Some(conn) = self.parse_lsof_line(line) {
                connections.push(conn);
            }
        }

        // Deduplicate and group by process
        connections.sort_by(|a, b| a.process.cmp(&b.process));
        connections.dedup_by(|a, b| {
            a.process == b.process && a.local_addr == b.local_addr && a.remote_addr == b.remote_addr
        });

        Ok(connections)
    }

    fn parse_lsof_line(&self, line: &str) -> Option<NetworkConnection> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        
        if parts.len() < 9 {
            return None;
        }

        let process = parts[0].to_string();
        let pid = parts[1].parse().ok()?;
        let connection_info = parts[8];

        // Parse connection info: protocol@local->remote or protocol@local
        let re = Regex::new(r"(TCP|UDP)@?(.+?)(?:->(.+))?$").ok()?;
        let caps = re.captures(connection_info)?;

        let protocol = caps.get(1)?.as_str().to_string();
        let local_addr = caps.get(2)?.as_str().to_string();
        let remote_addr = caps.get(3).map(|m| m.as_str()).unwrap_or("*").to_string();

        // Determine state from the line
        let state = if parts.len() > 9 {
            parts[9].to_string()
        } else if remote_addr == "*" {
            "LISTEN".to_string()
        } else {
            "ESTABLISHED".to_string()
        };

        Some(NetworkConnection {
            process,
            pid,
            protocol,
            local_addr,
            remote_addr,
            state,
            blocked: false,
        })
    }
}

pub struct PfController {
    anchor_path: String,
    rules: HashMap<String, PfRule>,
}

#[derive(Debug, Clone)]
pub struct PfRule {
    pub action: PfAction,
    pub process: String,
    pub protocol: Option<String>,
    pub port: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PfAction {
    Block,
    Pass,
}

impl PfController {
    pub fn new(anchor_path: String) -> Self {
        Self {
            anchor_path,
            rules: HashMap::new(),
        }
    }

    pub fn load_rules(&mut self) -> Result<()> {
        if let Ok(contents) = fs::read_to_string(&self.anchor_path) {
            self.rules = self.parse_rules(&contents);
        }
        Ok(())
    }

    fn parse_rules(&self, contents: &str) -> HashMap<String, PfRule> {
        let mut rules = HashMap::new();
        
        for line in contents.lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some(rule) = self.parse_rule_line(line) {
                rules.insert(rule.process.clone(), rule);
            }
        }

        rules
    }

    fn parse_rule_line(&self, line: &str) -> Option<PfRule> {
        // Parse lines like: block drop out quick on en0 proto tcp from any to any port 443 user _spotify
        let parts: Vec<&str> = line.split_whitespace().collect();
        
        if parts.is_empty() {
            return None;
        }

        let action = match parts[0] {
            "block" => PfAction::Block,
            "pass" => PfAction::Pass,
            _ => return None,
        };

        // Extract process name from "user _processname"
        let process = if let Some(pos) = parts.iter().position(|&p| p == "user") {
            parts.get(pos + 1)?.trim_start_matches('_').to_string()
        } else {
            return None;
        };

        // Extract protocol
        let protocol = if let Some(pos) = parts.iter().position(|&p| p == "proto") {
            parts.get(pos + 1).map(|s| s.to_string())
        } else {
            None
        };

        // Extract port
        let port = if let Some(pos) = parts.iter().position(|&p| p == "port") {
            parts.get(pos + 1).and_then(|s| s.parse().ok())
        } else {
            None
        };

        Some(PfRule {
            action,
            process,
            protocol,
            port,
        })
    }

    pub fn add_block_rule(&mut self, process: &str, protocol: Option<&str>, port: Option<u16>) {
        self.rules.insert(
            process.to_string(),
            PfRule {
                action: PfAction::Block,
                process: process.to_string(),
                protocol: protocol.map(|s| s.to_string()),
                port,
            },
        );
    }

    pub fn remove_rule(&mut self, process: &str) {
        self.rules.remove(process);
    }

    pub fn is_blocked(&self, process: &str) -> bool {
        self.rules
            .get(process)
            .map(|r| r.action == PfAction::Block)
            .unwrap_or(false)
    }

    pub fn save_rules(&self) -> Result<()> {
        let mut contents = String::from("# Razor network filtering rules\n\n");

        for rule in self.rules.values() {
            let action = match rule.action {
                PfAction::Block => "block drop out quick",
                PfAction::Pass => "pass out quick",
            };

            let proto = rule.protocol.as_deref().unwrap_or("tcp");
            let port_clause = if let Some(port) = rule.port {
                format!(" port {}", port)
            } else {
                String::new()
            };

            contents.push_str(&format!(
                "{} on en0 proto {} from any to any{} user _{}\n",
                action, proto, port_clause, rule.process
            ));
        }

        fs::write(&self.anchor_path, contents)
            .context("Failed to write pf anchor file")?;

        Ok(())
    }

    pub fn load_anchor(&self) -> Result<()> {
        if !std::path::Path::new(&self.anchor_path).exists() {
            return Ok(());
        }

        Command::new("pfctl")
            .args(["-a", "razor", "-f", &self.anchor_path])
            .output()
            .context("Failed to load pf anchor")?;

        Ok(())
    }

    pub fn enable_pf(&self) -> Result<()> {
        Command::new("pfctl")
            .arg("-e")
            .output()
            .context("Failed to enable pf")?;

        Ok(())
    }

    pub fn flush_rules(&self) -> Result<()> {
        Command::new("pfctl")
            .args(["-a", "razor", "-F", "all"])
            .output()
            .context("Failed to flush pf rules")?;

        Ok(())
    }
}
