pub fn mtof(midi: u8) -> f32 {
    2.0f32.powf((midi as f32 - 69.0) / 12.0) * 440.0
}
