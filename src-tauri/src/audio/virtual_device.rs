use cpal::traits::{DeviceTrait, HostTrait};

#[derive(Debug, PartialEq, serde::Serialize, Clone)]
pub enum VirtualDeviceStatus {
    Ready { device_name: String },
    NotInstalled,
    NotSelected,
}

#[cfg(target_os = "macos")]
const VIRTUAL_DEVICE_NAMES: &[&str] = &["BlackHole"];

#[cfg(target_os = "windows")]
const VIRTUAL_DEVICE_NAMES: &[&str] = &["CABLE Input", "VB-Audio"];

#[cfg(target_os = "linux")]
const VIRTUAL_DEVICE_NAMES: &[&str] = &["VirtualMicSource", "soundboard_virtual"];

pub fn detect_virtual_input_device() -> Option<String> {
    let host = cpal::default_host();
    host.input_devices().ok()?.find_map(|d| {
        d.name().ok().filter(|name| {
            VIRTUAL_DEVICE_NAMES.iter().any(|&vname| name.contains(vname))
        })
    })
}

pub fn detect_virtual_output_device() -> Option<String> {
    let host = cpal::default_host();
    host.output_devices().ok()?.find_map(|d| {
        d.name().ok().filter(|name| {
            VIRTUAL_DEVICE_NAMES.iter().any(|&vname| name.contains(vname))
        })
    })
}

pub fn check_virtual_device_installed() -> bool {
    detect_virtual_output_device().is_some() || detect_virtual_input_device().is_some()
}

/// On Linux, create a PipeWire/PulseAudio virtual source using pactl.
#[cfg(target_os = "linux")]
pub fn setup_linux_virtual_device() -> Result<(), String> {
    use std::process::Command;

    let _sink_out = Command::new("pactl")
        .args(["load-module", "module-null-sink",
               "sink_name=soundboard_virtual_sink",
               "sink_properties=device.description=SoundboardVirtualSink"])
        .output()
        .map_err(|e| e.to_string())?;

    let _source_out = Command::new("pactl")
        .args(["load-module", "module-virtual-source",
               "source_name=soundboard_virtual",
               "master=soundboard_virtual_sink.monitor",
               "source_properties=device.description=SoundboardMicrophone"])
        .output()
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn setup_linux_virtual_device() -> Result<(), String> {
    Err("Linux-only function".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_returns_bool_without_panic() {
        let _ = check_virtual_device_installed();
    }
}
