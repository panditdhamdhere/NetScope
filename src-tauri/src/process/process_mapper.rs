//! Maps process IDs to human-readable process names.

use parking_lot::Mutex;
use std::collections::HashMap;
use sysinfo::{Pid, ProcessesToUpdate, System};

/// Trait for resolving process names from PIDs.
pub trait ProcessNameResolver: Send + Sync {
    fn resolve_name(&self, pid: u32) -> Option<String>;
    fn refresh(&self);
}

/// Sysinfo-backed process name mapper with caching.
pub struct ProcessMapper {
    system: Mutex<System>,
    cache: Mutex<HashMap<u32, String>>,
}

impl Default for ProcessMapper {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessMapper {
    pub fn new() -> Self {
        Self {
            system: Mutex::new(System::new()),
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn friendly_name(raw: &str) -> String {
        let lower = raw.to_lowercase();
        if lower.contains("chrome") || lower.contains("chromium") {
            "Google Chrome".to_string()
        } else if lower.contains("firefox") {
            "Firefox".to_string()
        } else if lower.contains("cursor") {
            "Cursor".to_string()
        } else if lower.contains("code") || lower.contains("vscode") {
            "VSCode".to_string()
        } else if lower.contains("spotify") {
            "Spotify".to_string()
        } else if lower.contains("discord") {
            "Discord".to_string()
        } else if lower.contains("slack") {
            "Slack".to_string()
        } else if lower.contains("docker") {
            "Docker".to_string()
        } else if lower.contains("safari") {
            "Safari".to_string()
        } else {
            raw.to_string()
        }
    }
}

impl ProcessNameResolver for ProcessMapper {
    fn refresh(&self) {
        let mut system = self.system.lock();
        system.refresh_processes(ProcessesToUpdate::All, true);

        let mut cache = self.cache.lock();
        cache.clear();
        for (pid, process) in system.processes() {
            cache.insert(pid.as_u32(), Self::friendly_name(&process.name().to_string_lossy()));
        }
    }

    fn resolve_name(&self, pid: u32) -> Option<String> {
        if pid == 0 {
            return Some("System".to_string());
        }

        {
            let cache = self.cache.lock();
            if let Some(name) = cache.get(&pid) {
                return Some(name.clone());
            }
        }

        self.refresh();

        let cache = self.cache.lock();
        cache.get(&pid).cloned().or_else(|| {
            let system = self.system.lock();
            system
                .process(Pid::from_u32(pid))
                .map(|p| Self::friendly_name(&p.name().to_string_lossy()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friendly_name_mapping() {
        assert_eq!(ProcessMapper::friendly_name("Google Chrome Helper"), "Google Chrome");
        assert_eq!(ProcessMapper::friendly_name("Cursor Helper"), "Cursor");
        assert_eq!(ProcessMapper::friendly_name("myapp"), "myapp");
    }

    #[test]
    fn zero_pid_is_system() {
        let mapper = ProcessMapper::new();
        assert_eq!(mapper.resolve_name(0), Some("System".to_string()));
    }
}
