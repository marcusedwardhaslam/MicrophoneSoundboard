use crate::audio::mixer::{AtomicF32, SoundPlayer};
use cpal::{
    traits::{DeviceTrait, StreamTrait},
    Stream, StreamConfig,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

pub fn build_output_stream(
    device: &cpal::Device,
    config: &StreamConfig,
    mic_consumer: Arc<Mutex<ringbuf::HeapConsumer<f32>>>,
    active_sound: Arc<Mutex<Option<SoundPlayer>>>,
    is_playing: Arc<AtomicBool>,
    mic_level: AtomicF32,
    duck_factor: AtomicF32,
    master_level: AtomicF32,
    mic_muted: Arc<AtomicBool>,
    in_channels: u16,
) -> Result<Stream, String> {
    let err_fn = |err| eprintln!("output stream error: {err}");
    let out_channels = config.channels as usize;
    let in_ch = in_channels as usize;

    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let ml = mic_level.load();
                let df = duck_factor.load();
                let master = master_level.load();
                let playing = is_playing.load(Ordering::Relaxed);
                let muted = mic_muted.load(Ordering::Relaxed);
                let effective_mic = if muted {
                    0.0
                } else {
                    ml * if playing { df } else { 1.0 }
                };

                let mut consumer = mic_consumer.try_lock();
                let mut sound = active_sound.try_lock();

                let mut sound_finished = false;

                // Iterate per output frame so we consume exactly in_ch mic samples
                // per frame regardless of how many output channels there are.
                for frame in data.chunks_mut(out_channels) {
                    // Average in_ch input samples into a single mono mic value.
                    let mic_mono = if let Ok(ref mut cons) = consumer {
                        let mut sum = 0.0f32;
                        for _ in 0..in_ch {
                            sum += cons.pop().unwrap_or(0.0);
                        }
                        sum / in_ch as f32
                    } else {
                        0.0
                    };

                    // Apply mic and sound to every channel of this output frame.
                    for ch_sample in frame.iter_mut() {
                        let sound_sample = if let Ok(ref mut s) = sound {
                            if let Some(ref mut player) = **s {
                                match player.next_sample() {
                                    Some(v) => v,
                                    None => {
                                        sound_finished = true;
                                        0.0
                                    }
                                }
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        };

                        *ch_sample = (mic_mono * effective_mic + sound_sample) * master;
                    }
                }

                if sound_finished {
                    if let Ok(ref mut s) = sound {
                        **s = None;
                    }
                    is_playing.store(false, Ordering::Relaxed);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| e.to_string())?;

    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

/// Build a monitor output stream that plays only sound clips (no mic passthrough).
/// This lets the user hear their own soundboard clips on their local speakers.
pub fn build_monitor_stream(
    device: &cpal::Device,
    config: &StreamConfig,
    monitor_sound: Arc<Mutex<Option<SoundPlayer>>>,
    monitor_volume: AtomicF32,
) -> Result<Stream, String> {
    let err_fn = |err| eprintln!("monitor stream error: {err}");
    let out_channels = config.channels as usize;

    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let vol = monitor_volume.load();
                let mut sound = monitor_sound.try_lock();
                let mut sound_finished = false;

                for frame in data.chunks_mut(out_channels) {
                    for ch_sample in frame.iter_mut() {
                        let sound_sample = if let Ok(ref mut s) = sound {
                            if let Some(ref mut player) = **s {
                                match player.next_sample() {
                                    Some(v) => v,
                                    None => {
                                        sound_finished = true;
                                        0.0
                                    }
                                }
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        };
                        *ch_sample = sound_sample * vol;
                    }
                }

                if sound_finished {
                    if let Ok(ref mut s) = sound {
                        **s = None;
                    }
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| e.to_string())?;

    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}
