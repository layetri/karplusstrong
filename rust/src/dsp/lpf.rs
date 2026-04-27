use crate::io::buffer::Buffer;

pub struct LowPassFilter {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,

    in_mem: [i16; 2],
    out_mem: [i16; 2],

    frequency: f32,
    sample_rate: f32,
    ff: f32,

    sample: f32,
    index: usize,
    delay_time: usize,
    buffer_size: usize,
}

impl LowPassFilter {
    pub fn new(frequency: f32, sample_rate: f32, buffer_size: usize) -> Self {
        let mut lpf = Self {
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,

            in_mem: [0, 0],
            out_mem: [0, 0],

            frequency: 0.0,
            sample_rate,
            ff: 0.0,
            sample: 0.0,
            index: 0,
            delay_time: 0,
            buffer_size,
        };
        lpf.set_frequency(frequency);
        lpf
    }

    pub fn tick(&mut self) {
        self.index = (self.index + 1) % self.buffer_size;
    }

    pub fn process(&mut self, sample: i16) -> i16 {
        let result = self.b0 * sample as f32
            + self.b1 * self.in_mem[0] as f32
            + self.b2 * self.in_mem[0] as f32
            + self.a1 * self.out_mem[0] as f32
            + self.a2 * self.out_mem[1] as f32;

        self.in_mem[1] = self.in_mem[0];
        self.in_mem[0] = sample;

        self.out_mem[1] = self.out_mem[0];
        self.out_mem[0] = result as i16;

        result as i16
    }

    pub fn set_frequency(&mut self, frequency: f32) {
        if frequency != self.frequency {
            self.ff = frequency / self.sample_rate;
            self.frequency = frequency;
            self.frequency_handler();
        }
    }

    pub fn set_cutoff(&mut self, frequency: f32) {
        self.set_frequency(frequency);
    }

    pub fn set_delay_time(&mut self, delay_time: usize) {
        self.delay_time = delay_time;
    }

    pub fn get_frequency(&self) -> f32 {
        self.frequency
    }

    fn frequency_handler(&mut self) {
        let ita = 1.0 / (std::f32::consts::PI * self.ff).tan();
        let q = 2.0_f32.sqrt();
        self.b0 = 1.0f32 / (1.0 + q * ita + ita * ita);
        self.b1 = 2.0 * self.b0;
        self.b2 = self.b0;
        self.a1 = 2.0 * (ita * ita - 1.0) * self.b0;
        self.a2 = -(1.0 - q * ita + ita * ita) * self.b0;
    }
}
