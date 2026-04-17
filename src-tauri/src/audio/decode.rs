use rodio::Source;
use std::fs::File;
use std::io::BufReader;

/// Decode an audio file to f32 samples at the given sample_rate and channel count.
pub fn decode_file(path: &str, target_sample_rate: u32, target_channels: u16) -> Result<Vec<f32>, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open {path}: {e}"))?;
    let reader = BufReader::new(file);
    let decoder = rodio::Decoder::new(reader).map_err(|e| format!("Cannot decode {path}: {e}"))?;

    let uniform = rodio::source::UniformSourceIterator::new(
        decoder.convert_samples::<f32>(),
        target_channels,
        target_sample_rate,
    );

    Ok(uniform.collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_minimal_wav(path: &str) {
        // 44-byte WAV: 1 channel, 44100 Hz, 16-bit, 1 silent sample
        let mut f = std::fs::File::create(path).unwrap();
        let data_size: u32 = 2;
        let header: Vec<u8> = [
            b"RIFF".to_vec(),
            (36u32 + data_size).to_le_bytes().to_vec(),
            b"WAVE".to_vec(),
            b"fmt ".to_vec(),
            16u32.to_le_bytes().to_vec(),
            1u16.to_le_bytes().to_vec(),
            1u16.to_le_bytes().to_vec(),
            44100u32.to_le_bytes().to_vec(),
            88200u32.to_le_bytes().to_vec(),
            2u16.to_le_bytes().to_vec(),
            16u16.to_le_bytes().to_vec(),
            b"data".to_vec(),
            data_size.to_le_bytes().to_vec(),
            0i16.to_le_bytes().to_vec(),
        ].concat();
        f.write_all(&header).unwrap();
    }

    #[test]
    fn decode_nonexistent_file_returns_error() {
        let result = decode_file("/nonexistent/path/to/file.wav", 48000, 2);
        assert!(result.is_err());
    }

    #[test]
    fn decode_wav_returns_samples() {
        let path = std::env::temp_dir().join("test_soundboard.wav");
        write_minimal_wav(path.to_str().unwrap());
        let result = decode_file(path.to_str().unwrap(), 44100, 1);
        let samples = result.expect("decode failed");
        assert!(!samples.is_empty(), "decoded Vec<f32> should not be empty");
        std::fs::remove_file(path).ok();
    }
}
