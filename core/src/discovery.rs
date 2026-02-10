//! mDNS discovery module.
//!
//! Provides helpers for constructing mDNS service records.
//! The actual mDNS registration/browsing is done by platform code:
//! - Android: NsdManager
//! - macOS: NetService / NWBrowser
//!
//! The Rust core provides a pure-Rust fallback using mdns-sd for testing
//! and for platforms that don't need native mDNS APIs.

use crate::types::{DeviceId, DeviceInfo, DeviceStatus, TransferConfig};
use crate::{Result, SwiftDropError, DEFAULT_QUIC_PORT, DEFAULT_TCP_PORT, PROTOCOL_VERSION};
use mdns_sd::{ServiceDaemon, ServiceInfo, ServiceEvent};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tracing::{info, warn, debug};

/// mDNS service type for SwiftDrop
pub const SERVICE_TYPE: &str = "_swiftdrop._tcp.local.";

/// Discovery manager using mdns-sd (pure Rust).
pub struct DiscoveryManager {
    daemon: ServiceDaemon,
    our_service_name: String,
    discovered: Arc<Mutex<HashMap<String, DeviceInfo>>>,
}

impl DiscoveryManager {
    /// Create and register our mDNS service.
    pub fn new(config: &TransferConfig) -> Result<Self> {
        let daemon = ServiceDaemon::new()
            .map_err(|e| SwiftDropError::Discovery(format!("mDNS daemon failed: {}", e)))?;

        let instance_name = format!("{}._swiftdrop._tcp.local.", config.device_id.0);

        let mut properties = HashMap::new();
        properties.insert("v".to_string(), PROTOCOL_VERSION.to_string());
        properties.insert("id".to_string(), config.device_id.0.clone());
        properties.insert("name".to_string(), config.device_name.clone());
        properties.insert("port".to_string(), config.quic_port.to_string());
        properties.insert("tcp".to_string(), config.tcp_port.to_string());
        properties.insert("cap".to_string(), "quic,tcp".to_string());
        properties.insert("status".to_string(), "idle".to_string());

        let service = ServiceInfo::new(
            SERVICE_TYPE,
            &config.device_id.0,
            &format!("{}.", config.device_name),
            "",
            config.quic_port,
            properties,
        )
        .map_err(|e| SwiftDropError::Discovery(format!("ServiceInfo creation failed: {}", e)))?;

        daemon.register(service)
            .map_err(|e| SwiftDropError::Discovery(format!("mDNS register failed: {}", e)))?;

        info!("mDNS service registered: {}", config.device_name);

        Ok(Self {
            daemon,
            our_service_name: config.device_id.0.clone(),
            discovered: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Start browsing for other SwiftDrop devices.
    /// Returns a channel that receives newly discovered devices.
    pub fn start_browsing(&self) -> Result<mpsc::Receiver<DeviceInfo>> {
        let receiver = self.daemon.browse(SERVICE_TYPE)
            .map_err(|e| SwiftDropError::Discovery(format!("mDNS browse failed: {}", e)))?;

        let (tx, rx) = mpsc::channel(32);
        let discovered = self.discovered.clone();
        let our_name = self.our_service_name.clone();

        tokio::spawn(async move {
            while let Ok(event) = receiver.recv() {
                match event {
                    ServiceEvent::ServiceResolved(info) => {
                        // Skip our own service
                        let props = info.get_properties();
                        let device_id = props.get_property_val_str("id")
                            .unwrap_or_default().to_string();
                        if device_id == our_name {
                            continue;
                        }

                        let device_info = DeviceInfo {
                            device_id: DeviceId(device_id.clone()),
                            device_name: props.get_property_val_str("name")
                                .unwrap_or_default().to_string(),
                            addresses: info.get_addresses().iter()
                                .map(|a| a.to_string()).collect(),
                            quic_port: props.get_property_val_str("port")
                                .and_then(|p| p.parse().ok())
                                .unwrap_or(DEFAULT_QUIC_PORT),
                            tcp_port: props.get_property_val_str("tcp")
                                .and_then(|p| p.parse().ok())
                                .unwrap_or(DEFAULT_TCP_PORT),
                            capabilities: props.get_property_val_str("cap")
                                .unwrap_or_default()
                                .split(',')
                                .map(|s| s.to_string())
                                .collect(),
                            status: DeviceStatus::from_str(
                                props.get_property_val_str("status").unwrap_or("idle"),
                            ),
                            is_hotspot: false, // Detected at platform layer
                        };

                        debug!("Discovered device: {} ({})",
                            device_info.device_name, device_info.device_id.0);

                        {
                            let mut map = discovered.lock().unwrap();
                            map.insert(device_id, device_info.clone());
                        }

                        let _ = tx.send(device_info).await;
                    }
                    ServiceEvent::ServiceRemoved(_, name) => {
                        debug!("Device removed: {}", name);
                        let mut map = discovered.lock().unwrap();
                        map.remove(&name);
                    }
                    _ => {}
                }
            }
        });

        Ok(rx)
    }

    /// Get all currently discovered devices.
    pub fn get_discovered_devices(&self) -> Vec<DeviceInfo> {
        let map = self.discovered.lock().unwrap();
        map.values().cloned().collect()
    }

    /// Update our status in mDNS TXT records.
    pub fn update_status(&self, _status: DeviceStatus) {
        // In a full implementation, re-register with updated TXT records
        debug!("Status update requested (not yet re-registering mDNS)");
    }

    /// Stop discovery and unregister.
    pub fn shutdown(self) {
        let _ = self.daemon.shutdown();
        info!("mDNS discovery shut down");
    }
}

/// Information extracted from mDNS for platform bridging.
/// Platform code (Android NSD, macOS Bonjour) uses these to construct
/// native mDNS registrations.
#[derive(Debug, Clone)]
pub struct MdnsServiceRecord {
    pub service_type: String,
    pub instance_name: String,
    pub port: u16,
    pub txt_records: HashMap<String, String>,
}

/// Build an mDNS service record for platform-native registration.
pub fn build_service_record(config: &TransferConfig) -> MdnsServiceRecord {
    let mut txt = HashMap::new();
    txt.insert("v".into(), PROTOCOL_VERSION.to_string());
    txt.insert("id".into(), config.device_id.0.clone());
    txt.insert("name".into(), config.device_name.clone());
    txt.insert("port".into(), config.quic_port.to_string());
    txt.insert("tcp".into(), config.tcp_port.to_string());
    txt.insert("cap".into(), "quic,tcp".into());
    txt.insert("status".into(), "idle".into());

    MdnsServiceRecord {
        service_type: "_swiftdrop._tcp".into(),
        instance_name: config.device_name.clone(),
        port: config.quic_port,
        txt_records: txt,
    }
}
