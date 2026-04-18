use cpal::traits::{DeviceTrait, HostTrait};
use cpal::StreamConfig;
use crossbeam_channel::{bounded, Sender};
use std::sync::Arc;
use tauri::AppHandle;
use tauri::Emitter;

use crate::audio::{
    build_input_stream, build_output_stream, decode_file,
    output::build_monitor_stream,
    mixer::{MixerState, SoundPlayer},
};
use crate::config::Config;

#[derive(Debug)]
pub enum AudioCommand {
    TriggerSound { file_path: String, volume: f32 },
    SetMicLevel(f32),
    SetDuckFactor(f32),
    SetMasterLevel(f32),
    SetMonitorVolume(f32),
    SetInputDevice(String),
    SetOutputDevice(String),
    SetMonitorDevice(String),
    SetMicMuted(bool),
    Stop,
}

pub struct AudioEngine {
    pub sender: Sender<AudioCommand>,
}

impl AudioEngine {
    pub fn spawn(config: &Config, app: AppHandle) -> Self {
        let (tx, rx) = bounded::<AudioCommand>(64);

        let mic_level = config.mic_level;
        let duck_factor = config.duck_factor;
        let master_level = config.master_level;
        let monitor_vol = config.monitor_volume;
        let input_name = config.selected_input_device.clone();
        let output_name = config.selected_output_device.clone();
        let monitor_name = config.selected_monitor_device.clone();

        std::thread::Builder::new()
            .name("audio-engine".to_string())
            .spawn(move || {
                let mixer = Arc::new(MixerState::new(mic_level, duck_factor, master_level, monitor_vol));

                let host = cpal::default_host();

                let input_device = if input_name.is_empty() {
                    host.default_input_device()
                } else {
                    host.input_devices()
                        .ok()
                        .and_then(|mut d| {
                            d.find(|dev| dev.name().ok().as_deref() == Some(&input_name))
                        })
                        .or_else(|| host.default_input_device())
                };

                let output_device = if output_name.is_empty() {
                    host.default_output_device()
                } else {
                    host.output_devices()
                        .ok()
                        .and_then(|mut d| {
                            d.find(|dev| dev.name().ok().as_deref() == Some(&output_name))
                        })
                        .or_else(|| host.default_output_device())
                };

                // Monitor device: user's local speakers/headphones to hear clips
                let monitor_device = if monitor_name.is_empty() {
                    host.default_output_device()
                } else {
                    host.output_devices()
                        .ok()
                        .and_then(|mut d| {
                            d.find(|dev| dev.name().ok().as_deref() == Some(&monitor_name))
                        })
                        .or_else(|| host.default_output_device())
                };

                if let (Some(ref in_dev), Some(ref out_dev)) = (input_device, output_device) {
                    let in_config: StreamConfig = in_dev
                        .default_input_config()
                        .map(|c| c.into())
                        .unwrap_or_else(|_| StreamConfig {
                            channels: 1,
                            sample_rate: cpal::SampleRate(48000),
                            buffer_size: cpal::BufferSize::Default,
                        });

                    let out_config: StreamConfig = out_dev
                        .default_output_config()
                        .map(|c| c.into())
                        .unwrap_or_else(|_| StreamConfig {
                            channels: 2,
                            sample_rate: cpal::SampleRate(48000),
                            buffer_size: cpal::BufferSize::Default,
                        });

                    let _input_stream =
                        build_input_stream(in_dev, &in_config, mixer.mic_producer.clone()).ok();

                    let _output_stream = build_output_stream(
                        out_dev,
                        &out_config,
                        mixer.mic_consumer.clone(),
                        mixer.active_sound.clone(),
                        mixer.is_playing.clone(),
                        mixer.mic_level.clone(),
                        mixer.duck_factor.clone(),
                        mixer.master_level.clone(),
                        mixer.mic_muted.clone(),
                        in_config.channels,
                    )
                    .ok();

                    // Build monitor stream on user's local speakers
                    let (_monitor_stream, mon_sr, mon_ch) = if let Some(ref mon_dev) = monitor_device {
                        let mon_config: StreamConfig = mon_dev
                            .default_output_config()
                            .map(|c| c.into())
                            .unwrap_or_else(|_| StreamConfig {
                                channels: 2,
                                sample_rate: cpal::SampleRate(48000),
                                buffer_size: cpal::BufferSize::Default,
                            });
                        let sr = mon_config.sample_rate.0;
                        let ch = mon_config.channels;
                        let stream = build_monitor_stream(
                            mon_dev,
                            &mon_config,
                            mixer.monitor_sound.clone(),
                            mixer.monitor_volume.clone(),
                        )
                        .ok();
                        (stream, sr, ch)
                    } else {
                        (None, 0, 0)
                    };

                    let out_sr = out_config.sample_rate.0;
                    let out_ch = out_config.channels;

                    // Watcher thread: emits sound-stopped event when playback ends
                    let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let watcher_stop = stop_flag.clone();
                    let watcher_is_playing = mixer.is_playing.clone();
                    let watcher_app = app.clone();
                    std::thread::Builder::new()
                        .name("sound-watcher".to_string())
                        .spawn(move || {
                            let mut was_playing = false;
                            loop {
                                if watcher_stop.load(std::sync::atomic::Ordering::Relaxed) {
                                    break;
                                }
                                let now_playing =
                                    watcher_is_playing.load(std::sync::atomic::Ordering::Relaxed);
                                if was_playing && !now_playing {
                                    watcher_app.emit("sound-stopped", ()).ok();
                                }
                                was_playing = now_playing;
                                std::thread::sleep(std::time::Duration::from_millis(50));
                            }
                        })
                        .ok();

                    for cmd in rx {
                        match cmd {
                            AudioCommand::TriggerSound { file_path, volume } => {
                                match decode_file(&file_path, out_sr, out_ch) {
                                    Ok(samples) => {
                                        let player = SoundPlayer::new(Arc::new(samples), volume);
                                        {
                                            let mut sound = mixer.active_sound.lock().unwrap();
                                            *sound = Some(player);
                                        }
                                        // Decode separately for monitor device (may have different sample rate)
                                        if mon_sr > 0 {
                                            if let Ok(mon_samples) = decode_file(&file_path, mon_sr, mon_ch) {
                                                let monitor_player = SoundPlayer::new(Arc::new(mon_samples), volume);
                                                let mut mon = mixer.monitor_sound.lock().unwrap();
                                                *mon = Some(monitor_player);
                                            }
                                        }
                                        mixer
                                            .is_playing
                                            .store(true, std::sync::atomic::Ordering::Relaxed);
                                        app.emit("sound-started", &file_path).ok();
                                    }
                                    Err(e) => eprintln!("decode error: {e}"),
                                }
                            }
                            AudioCommand::SetMicLevel(v) => mixer.mic_level.store(v),
                            AudioCommand::SetDuckFactor(v) => mixer.duck_factor.store(v),
                            AudioCommand::SetMasterLevel(v) => mixer.master_level.store(v),
                            AudioCommand::SetMonitorVolume(v) => mixer.monitor_volume.store(v),
                            AudioCommand::SetMicMuted(v) => {
                                mixer
                                    .mic_muted
                                    .store(v, std::sync::atomic::Ordering::Relaxed);
                            }
                            AudioCommand::SetInputDevice(_)
                            | AudioCommand::SetOutputDevice(_)
                            | AudioCommand::SetMonitorDevice(_) => {
                                eprintln!("Device change requires app restart to take effect");
                            }
                            AudioCommand::Stop => {
                                stop_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                                break;
                            }
                        }
                    }
                } else {
                    eprintln!("Audio engine: could not open input or output device.");
                    for cmd in rx {
                        if matches!(cmd, AudioCommand::Stop) {
                            break;
                        }
                    }
                }
            })
            .expect("failed to spawn audio-engine thread");

        AudioEngine { sender: tx }
    }

    pub fn send(&self, cmd: AudioCommand) {
        self.sender.send(cmd).ok();
    }
}
