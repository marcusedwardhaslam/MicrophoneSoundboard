use cpal::traits::{DeviceTrait, HostTrait};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AudioDevice {
    pub name: String,
    pub is_default: bool,
}

pub fn list_input_devices() -> Vec<AudioDevice> {
    let host = cpal::default_host();
    let default_name = host
        .default_input_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    host.input_devices()
        .map(|iter| {
            iter.filter_map(|d| d.name().ok())
                .map(|name| AudioDevice {
                    is_default: name == default_name,
                    name,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn list_output_devices() -> Vec<AudioDevice> {
    let host = cpal::default_host();
    let default_name = host
        .default_output_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    host.output_devices()
        .map(|iter| {
            iter.filter_map(|d| d.name().ok())
                .map(|name| AudioDevice {
                    is_default: name == default_name,
                    name,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn find_input_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.input_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

pub fn find_output_device(name: &str) -> Option<cpal::Device> {
    let host = cpal::default_host();
    host.output_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_devices_does_not_panic() {
        let _ = list_input_devices();
    }

    #[test]
    fn output_devices_does_not_panic() {
        let _ = list_output_devices();
    }

    #[test]
    fn find_nonexistent_device_returns_none() {
        assert!(find_input_device("__definitely_not_a_device__").is_none());
        assert!(find_output_device("__definitely_not_a_device__").is_none());
    }
}
