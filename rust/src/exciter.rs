use std::f32;

use rand::RngExt;

use crate::io::buffer::Buffer;

pub enum Exciter {
    Sine,
    Square,
    Impulse,
    Noise
}

impl Exciter {
    pub fn excite(&self, length: usize, sr: f32, buffer: &mut Buffer) {
        match self {
            Self::Sine => excite_sine(length, sr, buffer),
            Self::Square => excite_square(length, sr, buffer),
            Self::Impulse => excite_impulse(length, sr, buffer),
            Self::Noise => excite_noise(length, sr, buffer)
        }
    }
}

fn excite_sine(len: usize, sr: f32, buf: &mut Buffer) {
    let phase_step = 440.0 / sr;
    let mut phase = 0.0;

    for i in 0..len {
        let mut s: i16 = (f32::consts::PI * 2.0 * phase * 32768.0) as i16;
        s = (buf.read_ahead(i - 1) + s) / 2;
        buf.write_ahead(s, i);

        phase += phase_step;
        if phase > 1.0 {
            phase -= 1.0;
        }
    }
}

fn excite_square(len: usize, sr: f32, buf: &mut Buffer) {

}

fn excite_noise(len: usize, _: f32, buf: &mut Buffer) {
    let mut rng: rand::rngs::SmallRng = rand::make_rng();

    for i in 0..len {
        let s: i16 = rng.random_range(-32768..32767);
        buf.write_ahead(s, i);
    }
}

fn excite_impulse(len: usize, _: f32, buf: &mut Buffer) {
    for i in 0..len {
        let s = if i % 2 != 0 {
            32767
        } else {
            -32768
        };

        buf.write_ahead(s, i);
    }
}
