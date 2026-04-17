use cpal::{
    traits::{DeviceTrait, StreamTrait},
    Stream, StreamConfig,
};
use std::sync::{Arc, Mutex};

pub fn build_input_stream(
    device: &cpal::Device,
    config: &StreamConfig,
    producer: Arc<Mutex<ringbuf::HeapProducer<f32>>>,
) -> Result<Stream, String> {
    let err_fn = |err| eprintln!("mic input error: {err}");

    let stream = device
        .build_input_stream(
            config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                if let Ok(mut prod) = producer.try_lock() {
                    for &sample in data {
                        prod.push(sample).ok();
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
