use crate::app::CleanupItem;
use crate::core::definitions::cleanup::CLEANUP_TARGETS;
use crate::system::SystemInfo;
use anyhow::Result;
use std::fs;
use std::path::Path;

pub struct CleanupScanner {
    system_info: SystemInfo,
}

impl CleanupScanner {
    pub fn new(system_info: SystemInfo) -> Self {
        Self { system_info }
    }

    pub fn scan(&self) -> Result<Vec<CleanupItem>> {
        let mut items = Vec::new();

        for target in CLEANUP_TARGETS {
            if !crate::system::version_meets_minimum(&self.system_info.os_version, target.min_version) {
                continue;
            }

            if target.requires_root && !self.system_info.is_root() {
                continue;
            }

            if let Some(path) = target.path_pattern.resolve() {
                if path.exists() {
                    let size = calculate_dir_size(&path);
                    items.push(CleanupItem {
                        name: target.name.to_string(),
                        path: path.to_string_lossy().to_string(),
                        size,
                        selected: false,
                        is_directory: path.is_dir(),
                        children: Vec::new(),
                    });
                }
            }
        }

        Ok(items)
    }

    pub fn delete_item(&self, item: &CleanupItem) -> Result<()> {
        let path = Path::new(&item.path);
        
        if !path.exists() {
            return Ok(());
        }

        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }

        Ok(())
    }

    pub fn scan_directory_contents(&self, path: &Path) -> Result<Vec<CleanupItem>> {
        let mut items = Vec::new();

        if !path.is_dir() {
            return Ok(items);
        }

        let entries = fs::read_dir(path)?;

        for entry in entries {
            if let Ok(entry) = entry {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                let size = if path.is_dir() {
                    calculate_dir_size(&path)
                } else {
                    entry.metadata().map(|m| m.len()).unwrap_or(0)
                };

                items.push(CleanupItem {
                    name,
                    path: path.to_string_lossy().to_string(),
                    size,
                    selected: false,
                    is_directory: path.is_dir(),
                    children: Vec::new(),
                });
            }
        }

        items.sort_by(|a, b| b.size.cmp(&a.size));

        Ok(items)
    }
}

fn calculate_dir_size(path: &Path) -> u64 {
    let mut total = 0;

    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Ok(metadata) = entry.metadata() {
                    total += metadata.len();
                }
            } else if path.is_dir() {
                total += calculate_dir_size(&path);
            }
        }
    }

    total
}
