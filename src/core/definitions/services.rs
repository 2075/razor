use crate::system::SystemInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceCategory {
    Search,
    AI,
    Backup,
    Sharing,
    Privacy,
    Analytics,
    Media,
    Gaming,
    WindowManagement,
    Focus,
}

impl std::fmt::Display for ServiceCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceCategory::Search => write!(f, "Search"),
            ServiceCategory::AI => write!(f, "AI"),
            ServiceCategory::Backup => write!(f, "Backup"),
            ServiceCategory::Sharing => write!(f, "Sharing"),
            ServiceCategory::Privacy => write!(f, "Privacy"),
            ServiceCategory::Analytics => write!(f, "Analytics"),
            ServiceCategory::Media => write!(f, "Media"),
            ServiceCategory::Gaming => write!(f, "Gaming"),
            ServiceCategory::WindowManagement => write!(f, "Window Mgmt"),
            ServiceCategory::Focus => write!(f, "Focus"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceImpact {
    Low,
    Medium,
    High,
    VeryHigh,
}

impl std::fmt::Display for ResourceImpact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResourceImpact::Low => write!(f, "Low"),
            ResourceImpact::Medium => write!(f, "Medium"),
            ResourceImpact::High => write!(f, "High"),
            ResourceImpact::VeryHigh => write!(f, "Very High"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServiceDefinition {
    pub label: &'static str,
    pub description: &'static str,
    pub min_version: (u32, u32),
    pub max_version: Option<(u32, u32)>,
    pub category: ServiceCategory,
    pub impact: ResourceImpact,
    pub sip_protected: bool,
}

impl ServiceDefinition {
    pub fn available_for(&self, system_info: &SystemInfo) -> bool {
        crate::system::version_within_range(
            &system_info.os_version,
            self.min_version,
            self.max_version,
        )
    }

    pub fn can_modify(&self, system_info: &SystemInfo) -> bool {
        if self.sip_protected && system_info.sip_enabled {
            return false;
        }
        true
    }
}

pub const ALL_SERVICES: &[ServiceDefinition] = &[
    // macOS 15+ (Sequoia)
    ServiceDefinition {
        label: "com.apple.intelligenceplatformd",
        description: "Apple Intelligence platform daemon",
        min_version: (15, 0),
        max_version: None,
        category: ServiceCategory::AI,
        impact: ResourceImpact::High,
        sip_protected: true,
    },
    ServiceDefinition {
        label: "com.apple.intelligence.GenerativePlaygroundService",
        description: "Generative AI playground service",
        min_version: (15, 0),
        max_version: None,
        category: ServiceCategory::AI,
        impact: ResourceImpact::Medium,
        sip_protected: true,
    },
    
    // macOS 14+ (Sonoma)
    ServiceDefinition {
        label: "com.apple.GameController.gamecontrollerd",
        description: "Game controller daemon for Game Mode",
        min_version: (14, 0),
        max_version: None,
        category: ServiceCategory::Gaming,
        impact: ResourceImpact::Medium,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.GamePolicy",
        description: "Game policy and performance optimization",
        min_version: (14, 0),
        max_version: None,
        category: ServiceCategory::Gaming,
        impact: ResourceImpact::Medium,
        sip_protected: false,
    },
    
    // macOS 13+ (Ventura)
    ServiceDefinition {
        label: "com.apple.WindowManager",
        description: "Stage Manager window management",
        min_version: (13, 0),
        max_version: None,
        category: ServiceCategory::WindowManagement,
        impact: ResourceImpact::Medium,
        sip_protected: false,
    },
    
    // macOS 12+ (Monterey)
    ServiceDefinition {
        label: "com.apple.FocusUI",
        description: "Focus modes UI and management",
        min_version: (12, 0),
        max_version: None,
        category: ServiceCategory::Focus,
        impact: ResourceImpact::Low,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.donotdisturbd",
        description: "Do Not Disturb daemon",
        min_version: (12, 0),
        max_version: None,
        category: ServiceCategory::Focus,
        impact: ResourceImpact::Low,
        sip_protected: false,
    },
    
    // All versions
    ServiceDefinition {
        label: "com.apple.metadata.mds",
        description: "Spotlight metadata server (high CPU/disk usage)",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Search,
        impact: ResourceImpact::VeryHigh,
        sip_protected: true,
    },
    ServiceDefinition {
        label: "com.apple.metadata.mds.index",
        description: "Spotlight indexing service",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Search,
        impact: ResourceImpact::VeryHigh,
        sip_protected: true,
    },
    ServiceDefinition {
        label: "com.apple.Siri.agent",
        description: "Siri voice assistant agent",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::AI,
        impact: ResourceImpact::High,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.assistant_service",
        description: "Siri assistant service",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::AI,
        impact: ResourceImpact::High,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.backupd",
        description: "Time Machine backup daemon (high disk I/O)",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Backup,
        impact: ResourceImpact::VeryHigh,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.backupd-helper",
        description: "Time Machine backup helper",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Backup,
        impact: ResourceImpact::High,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.sharingd",
        description: "AirDrop, Handoff, Universal Clipboard",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Sharing,
        impact: ResourceImpact::High,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.rapportd",
        description: "Continuity and Handoff daemon",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Sharing,
        impact: ResourceImpact::Medium,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.locationd",
        description: "Location services daemon",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Privacy,
        impact: ResourceImpact::Medium,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.AnalyticsD",
        description: "Analytics and diagnostics collection",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Analytics,
        impact: ResourceImpact::Low,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.analyticsd",
        description: "System analytics daemon",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Analytics,
        impact: ResourceImpact::Low,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.Safari.SafeBrowsing.Service",
        description: "Safari safe browsing service",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Privacy,
        impact: ResourceImpact::Low,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.photoanalysisd",
        description: "Photos analysis and face detection (high CPU)",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Media,
        impact: ResourceImpact::VeryHigh,
        sip_protected: false,
    },
    ServiceDefinition {
        label: "com.apple.photolibraryd",
        description: "Photos library daemon",
        min_version: (10, 15),
        max_version: None,
        category: ServiceCategory::Media,
        impact: ResourceImpact::High,
        sip_protected: false,
    },
];

pub fn get_available_services(system_info: &SystemInfo) -> Vec<&'static ServiceDefinition> {
    ALL_SERVICES
        .iter()
        .filter(|s| s.available_for(system_info))
        .collect()
}
