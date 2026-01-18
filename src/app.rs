use crate::system::SystemInfo;
use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Cleanup,
    Services,
    Network,
}

impl AppMode {
    pub fn next(&self) -> Self {
        match self {
            AppMode::Cleanup => AppMode::Services,
            AppMode::Services => AppMode::Network,
            AppMode::Network => AppMode::Cleanup,
        }
    }

    pub fn previous(&self) -> Self {
        match self {
            AppMode::Cleanup => AppMode::Network,
            AppMode::Services => AppMode::Cleanup,
            AppMode::Network => AppMode::Services,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            AppMode::Cleanup => "Cleanup",
            AppMode::Services => "Services",
            AppMode::Network => "Network",
        }
    }

    pub fn tab_number(&self) -> usize {
        match self {
            AppMode::Cleanup => 1,
            AppMode::Services => 2,
            AppMode::Network => 3,
        }
    }
}

pub struct App {
    pub system_info: SystemInfo,
    pub mode: AppMode,
    pub should_quit: bool,
    pub show_help: bool,
    pub cleanup_state: CleanupState,
    pub services_state: ServicesState,
    pub network_state: NetworkState,
}

#[derive(Default)]
pub struct CleanupState {
    pub selected_index: usize,
    pub items: Vec<CleanupItem>,
    pub expanded: Vec<bool>,
}

#[derive(Clone)]
pub struct CleanupItem {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub selected: bool,
    pub is_directory: bool,
    pub children: Vec<CleanupItem>,
}

#[derive(Default)]
pub struct ServicesState {
    pub selected_index: usize,
    pub services: Vec<ServiceItem>,
}

#[derive(Clone)]
pub struct ServiceItem {
    pub label: String,
    pub description: String,
    pub running: bool,
    pub enabled: bool,
    pub min_version: String,
    pub sip_protected: bool,
    pub can_modify: bool,
}

#[derive(Default)]
pub struct NetworkState {
    pub selected_index: usize,
    pub connections: Vec<NetworkConnection>,
}

#[derive(Clone)]
pub struct NetworkConnection {
    pub process: String,
    pub pid: u32,
    pub protocol: String,
    pub local_addr: String,
    pub remote_addr: String,
    pub state: String,
    pub blocked: bool,
}

impl App {
    pub fn new(system_info: SystemInfo) -> Self {
        Self {
            system_info,
            mode: AppMode::Cleanup,
            should_quit: false,
            show_help: false,
            cleanup_state: CleanupState::default(),
            services_state: ServicesState::default(),
            network_state: NetworkState::default(),
        }
    }

    pub fn switch_mode(&mut self, mode: AppMode) {
        self.mode = mode;
    }

    pub fn next_mode(&mut self) {
        self.mode = self.mode.next();
    }

    pub fn previous_mode(&mut self) {
        self.mode = self.mode.previous();
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    pub fn handle_key(&mut self, key: crossterm::event::KeyCode) -> Result<()> {
        use crossterm::event::KeyCode;

        match key {
            KeyCode::Char('q') | KeyCode::Esc => self.quit(),
            KeyCode::Char('?') => self.toggle_help(),
            KeyCode::Char('1') => self.switch_mode(AppMode::Cleanup),
            KeyCode::Char('2') => self.switch_mode(AppMode::Services),
            KeyCode::Char('3') => self.switch_mode(AppMode::Network),
            KeyCode::Tab => self.next_mode(),
            KeyCode::BackTab => self.previous_mode(),
            _ => {
                match self.mode {
                    AppMode::Cleanup => self.handle_cleanup_key(key)?,
                    AppMode::Services => self.handle_services_key(key)?,
                    AppMode::Network => self.handle_network_key(key)?,
                }
            }
        }

        Ok(())
    }

    fn handle_cleanup_key(&mut self, key: crossterm::event::KeyCode) -> Result<()> {
        use crossterm::event::KeyCode;

        match key {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.cleanup_state.selected_index < self.cleanup_state.items.len().saturating_sub(1) {
                    self.cleanup_state.selected_index += 1;
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if self.cleanup_state.selected_index > 0 {
                    self.cleanup_state.selected_index -= 1;
                }
            }
            KeyCode::Char(' ') => {
                if let Some(item) = self.cleanup_state.items.get_mut(self.cleanup_state.selected_index) {
                    item.selected = !item.selected;
                }
            }
            KeyCode::Enter => {
                // Delete selected items
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_services_key(&mut self, key: crossterm::event::KeyCode) -> Result<()> {
        use crossterm::event::KeyCode;

        match key {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.services_state.selected_index < self.services_state.services.len().saturating_sub(1) {
                    self.services_state.selected_index += 1;
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if self.services_state.selected_index > 0 {
                    self.services_state.selected_index -= 1;
                }
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                // Toggle service
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_network_key(&mut self, key: crossterm::event::KeyCode) -> Result<()> {
        use crossterm::event::KeyCode;

        match key {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.network_state.selected_index < self.network_state.connections.len().saturating_sub(1) {
                    self.network_state.selected_index += 1;
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if self.network_state.selected_index > 0 {
                    self.network_state.selected_index -= 1;
                }
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                // Toggle block/allow
            }
            _ => {}
        }

        Ok(())
    }
}
