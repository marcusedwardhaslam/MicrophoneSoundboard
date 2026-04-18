use ringbuf::HeapRb;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

fn f32_to_u32(v: f32) -> u32 { v.to_bits() }
fn u32_to_f32(v: u32) -> f32 { f32::from_bits(v) }

#[derive(Clone)]
pub struct AtomicF32(Arc<AtomicU32>);

impl AtomicF32 {
    pub fn new(v: f32) -> Self {
        AtomicF32(Arc::new(AtomicU32::new(f32_to_u32(v))))
    }

    pub fn load(&self) -> f32 {
        u32_to_f32(self.0.load(Ordering::Relaxed))
    }

    pub fn store(&self, v: f32) {
        self.0.store(f32_to_u32(v), Ordering::Relaxed);
    }
}

pub struct SoundPlayer {
    pub samples: Arc<Vec<f32>>,
    pub position: usize,
    pub volume: f32,
}

impl SoundPlayer {
    pub fn new(samples: Arc<Vec<f32>>, volume: f32) -> Self {
        SoundPlayer { samples, position: 0, volume }
    }

    pub fn next_sample(&mut self) -> Option<f32> {
        if self.position < self.samples.len() {
            let s = self.samples[self.position] * self.volume;
            self.position += 1;
            Some(s)
        } else {
            None
        }
    }

    pub fn is_done(&self) -> bool {
        self.position >= self.samples.len()
    }
}

pub struct MixerState {
    pub mic_producer: Arc<std::sync::Mutex<ringbuf::HeapProducer<f32>>>,
    pub mic_consumer: Arc<std::sync::Mutex<ringbuf::HeapConsumer<f32>>>,
    pub active_sound: Arc<std::sync::Mutex<Option<SoundPlayer>>>,
    pub monitor_sound: Arc<std::sync::Mutex<Option<SoundPlayer>>>,
    pub is_playing: Arc<AtomicBool>,
    pub mic_level: AtomicF32,
    pub duck_factor: AtomicF32,
    pub master_level: AtomicF32,
    pub monitor_volume: AtomicF32,
    pub mic_muted: Arc<AtomicBool>,
}

impl MixerState {
    pub fn new(mic_level: f32, duck_factor: f32, master_level: f32, monitor_volume: f32) -> Self {
        let rb = HeapRb::<f32>::new(4096);
        let (producer, consumer) = rb.split();
        MixerState {
            mic_producer: Arc::new(std::sync::Mutex::new(producer)),
            mic_consumer: Arc::new(std::sync::Mutex::new(consumer)),
            active_sound: Arc::new(std::sync::Mutex::new(None)),
            monitor_sound: Arc::new(std::sync::Mutex::new(None)),
            is_playing: Arc::new(AtomicBool::new(false)),
            mic_level: AtomicF32::new(mic_level),
            duck_factor: AtomicF32::new(duck_factor),
            master_level: AtomicF32::new(master_level),
            monitor_volume: AtomicF32::new(monitor_volume),
            mic_muted: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_f32_roundtrip() {
        let a = AtomicF32::new(0.75);
        assert!((a.load() - 0.75).abs() < 1e-6);
        a.store(0.3);
        assert!((a.load() - 0.3).abs() < 1e-6);
    }

    #[test]
    fn sound_player_iterates_samples() {
        let samples = Arc::new(vec![0.1, 0.2, 0.3]);
        let mut player = SoundPlayer::new(samples, 1.0);
        assert!((player.next_sample().unwrap() - 0.1).abs() < 1e-6);
        assert!((player.next_sample().unwrap() - 0.2).abs() < 1e-6);
        assert!((player.next_sample().unwrap() - 0.3).abs() < 1e-6);
        assert!(player.next_sample().is_none());
        assert!(player.is_done());
    }

    #[test]
    fn sound_player_applies_volume() {
        let samples = Arc::new(vec![1.0]);
        let mut player = SoundPlayer::new(samples, 0.5);
        assert!((player.next_sample().unwrap() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn mixer_state_creates_without_panic() {
        let _ = MixerState::new(0.8, 0.2, 1.0, 0.8);
    }
}
