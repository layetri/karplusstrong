use crate::dsp::lpf::LowPassFilter;
use crate::io::buffer::Buffer;

pub struct DelayLine {
    y: Buffer,
    z: Buffer,
    lpf: LowPassFilter,

    feedback: f32,
    filter_frequency: f32,
    sample_rate: f32,

    delay_time: usize,
    position: usize,
}

impl DelayLine {
    pub fn new(delay_time: usize, feedback: f32, sample_rate: f32, input_size: usize) -> Self {
        Self {
            y: Buffer::new(input_size),
            z: Buffer::new(input_size),
            lpf: LowPassFilter::new(3000.0, sample_rate, input_size),
            feedback,
            filter_frequency: 3000.0,
            sample_rate,
            delay_time,
            position: 0,
        }
    }

    pub fn process(&mut self, x: &Buffer) -> i16 {
        let pos = self.position as isize;
        let dt = self.delay_time as isize;

        let new_y = x.get_sample(pos - dt) as f32
            + ((self.z.get_sample(pos - dt - 1) as f32
                + self.z.get_sample(pos - dt) as f32)
                * 0.5
                * self.feedback);
        self.y.write(new_y as i16);

        let lpf_out = self.lpf.process(&self.y, &mut self.z);
        let sample = ((self.y.get_sample(pos - dt) as i32 + lpf_out as i32) / 2) as i16;

        self.y.tick();
        self.z.tick();
        self.lpf.tick();

        sample
    }

    pub fn tick(&mut self) {
        self.position = (self.position + 1) % self.y.get_size();
    }

    pub fn set_delay_time(&mut self, delay_time: usize) {
        self.delay_time = delay_time;
        self.lpf.set_delay_time(delay_time);
    }

    pub fn set_feedback(&mut self, feedback: f32) {
        self.feedback = feedback;
    }

    pub fn set_filter_frequency(&mut self, frequency: f32) {
        self.filter_frequency = frequency;
        self.lpf.set_frequency(frequency);
    }

    pub fn get_filter_frequency(&self) -> f32 {
        self.filter_frequency
    }
}
