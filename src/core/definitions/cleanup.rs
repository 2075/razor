use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct CleanupTarget {
    pub name: &'static str,
    pub description: &'static str,
    pub path_pattern: PathPattern,
    pub requires_root: bool,
    pub min_version: (u32, u32),
}

#[derive(Debug, Clone)]
pub enum PathPattern {
    Exact(&'static str),
    HomeRelative(&'static str),
    Glob(&'static str),
}

impl PathPattern {
    pub fn resolve(&self) -> Option<PathBuf> {
        match self {
            PathPattern::Exact(path) => Some(PathBuf::from(*path)),
            PathPattern::HomeRelative(rel) => {
                std::env::var("HOME").ok().map(|home| {
                    PathBuf::from(home).join(*rel)
                })
            }
            PathPattern::Glob(pattern) => {
                // For glob patterns, return the base path
                if pattern.starts_with("~/") {
                    std::env::var("HOME").ok().map(|home| {
                        let without_tilde = &pattern[2..];
                        let base = without_tilde.split('*').next().unwrap_or("");
                        PathBuf::from(home).join(base)
                    })
                } else {
                    Some(PathBuf::from(pattern.split('*').next().unwrap_or(pattern)))
                }
            }
        }
    }
}

pub const CLEANUP_TARGETS: &[CleanupTarget] = &[
    CleanupTarget {
        name: "User Caches",
        description: "Application caches in user Library",
        path_pattern: PathPattern::HomeRelative("Library/Caches"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "System Caches",
        description: "System-level caches (requires root)",
        path_pattern: PathPattern::Exact("/Library/Caches"),
        requires_root: true,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "Xcode DerivedData",
        description: "Xcode build artifacts and derived data",
        path_pattern: PathPattern::HomeRelative("Library/Developer/Xcode/DerivedData"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "iOS Simulators",
        description: "iOS Simulator devices and data",
        path_pattern: PathPattern::HomeRelative("Library/Developer/CoreSimulator/Devices"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "Homebrew Cache",
        description: "Homebrew package cache",
        path_pattern: PathPattern::HomeRelative("Library/Caches/Homebrew"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "npm Cache",
        description: "npm package manager cache",
        path_pattern: PathPattern::HomeRelative(".npm"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "pnpm Cache",
        description: "pnpm package manager cache",
        path_pattern: PathPattern::HomeRelative("Library/pnpm"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "Yarn Cache",
        description: "Yarn package manager cache",
        path_pattern: PathPattern::HomeRelative("Library/Caches/Yarn"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "Trash",
        description: "User trash folder",
        path_pattern: PathPattern::HomeRelative(".Trash"),
        requires_root: false,
        min_version: (10, 15),
    },
    CleanupTarget {
        name: "Application Support Caches",
        description: "Caches within Application Support folders",
        path_pattern: PathPattern::HomeRelative("Library/Application Support"),
        requires_root: false,
        min_version: (10, 15),
    },
];
