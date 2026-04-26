use crate::io::buffer::Buffer;

pub struct LowPassFilter {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,

    frequency: f32,
    sample_rate: f32,
    ff: f64,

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

    pub fn process(&mut self, input: &Buffer, output: &mut Buffer) -> i16 {
        let smp = self.calculate_sample(input, output);
        self.sample = smp as f32;
        output.write(smp);
        smp
    }

    fn calculate_sample(&self, input: &Buffer, output: &Buffer) -> i16 {
        let i = self.index as isize;
        let result = self.b0 * input.get_sample(i) as f64
            + self.b1 * input.get_sample(i - 1) as f64
            + self.b2 * input.get_sample(i - 1) as f64
            + self.a1 * output.get_sample(i - 1) as f64
            + self.a2 * output.get_sample(i - 2) as f64;
        result as i16
    }

    pub fn set_frequency(&mut self, frequency: f32) {
        if frequency != self.frequency {
            self.ff = (frequency / self.sample_rate) as f64;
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
        let ita = 1.0 / (std::f64::consts::PI * self.ff).tan();
        let q = 2.0_f64.sqrt();
        self.b0 = 1.0 / (1.0 + q * ita + ita * ita);
        self.b1 = 2.0 * self.b0;
        self.b2 = self.b0;
        self.a1 = 2.0 * (ita * ita - 1.0) * self.b0;
        self.a2 = -(1.0 - q * ita + ita * ita) * self.b0;
    }
}
