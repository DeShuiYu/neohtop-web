

use std::sync::{Arc,Mutex};
use sysinfo::{Disks, Networks, System};
use crate::monitoring::{ProcessMonitor, SystemMonitor};

#[derive(Debug,Clone)]
pub struct AppState {
    /// System information handler
    pub sys: Arc<Mutex<System>>,
    /// Networks information handler
    pub networks: Arc<Mutex<Networks>>,
    /// Networks information handler
    pub disks: Arc<Mutex<Disks>>,
    /// Process monitoring component
    pub process_monitor: Arc<Mutex<ProcessMonitor>>,
    /// System statistics monitoring component
    pub system_monitor: Arc<Mutex<SystemMonitor>>,
}

impl AppState {
    /// Creates a new instance of the application state
    ///
    /// Initializes system monitoring and process tracking components
    ///
    /// # Returns
    ///
    /// A new `AppState` instance with initialized monitors
    pub fn new() -> Self {
        let sys = System::new_all();
        let disks = Disks::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();

        Self {
            process_monitor: Arc::new(Mutex::new(ProcessMonitor::new())),
            system_monitor: Arc::new(Mutex::new(SystemMonitor::new(&networks))),  
            sys: Arc::new(Mutex::new(sys)),
            disks: Arc::new(Mutex::new(disks)),
            networks: Arc::new(Mutex::new(networks)),
        }
    }
}