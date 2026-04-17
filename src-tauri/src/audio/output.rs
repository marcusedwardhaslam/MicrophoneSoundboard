use cpal::{
    traits::{DeviceTrait, StreamTrait},
    Stream, StreamConfig,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use crate::audio::mixer::{AtomicF32, SoundPlayer};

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
) -> Result<Stream, String> {
    let err_fn = |err| eprintln!("output stream error: {err}");

    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let ml = mic_level.load();
                let df = duck_factor.load();
                let master = master_level.load();
                let playing = is_playing.load(Ordering::Relaxed);
                let muted = mic_muted.load(Ordering::Relaxed);
                let effective_mic = if muted { 0.0 } else { ml * if playing { df } else { 1.0 } };

                let mut consumer = mic_consumer.try_lock();
                let mut sound = active_sound.try_lock();

                let mut sound_finished = false;

                for sample in data.iter_mut() {
                    let mic_sample = if let Ok(ref mut cons) = consumer {
                        cons.pop().unwrap_or(0.0)
                    } else {
                        0.0
                    };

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

                    *sample = (mic_sample * effective_mic + sound_sample) * master;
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
