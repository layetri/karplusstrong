use crate::{dsp::delay_line::DelayLine, exciter::Exciter, io::{buffer::Buffer, conv::mtof}};

pub struct Voice {
    buffer: Buffer,
    delay: DelayLine,
    exciter: Exciter,

    sr: f32,
    dt: usize,
    feedback: f32,

    retrig_t: usize,
    busy: bool
}

impl Voice {
    pub fn new(feedback: f32, sr: f32, exciter: Exciter) -> Self {
        let mut v = Self {
            buffer: Buffer::new(sr as usize),
            delay: DelayLine::new(10, feedback, sr, sr as usize),
            exciter: Exciter::Sine,

            sr,
            dt: 0,
            feedback,

            retrig_t: 0,
            busy: false
        };

        v.set_delay_time(440.0);

        v
    }

    pub fn pluck(&mut self, note: u8, vel: u8) {
        self.set_delay_time(mtof(note));

        self.retrig_t = 10;
        self.exciter.excite(self.retrig_t, self.sr, &mut self.buffer);
    }

    pub fn process(&mut self) -> i16 {
        let s = self.delay.process(self.buffer.get_current_sample());

        self.delay.tick();
        self.buffer.tick();

        if self.retrig_t > 0 {
            self.retrig_t -= 1;
        } else {
            self.buffer.write(0);
        };

        self.busy = s != 0;

        s
    }

    fn set_delay_time(&mut self, f: f32) {
        self.delay.set_delay_time((self.sr / f) as usize);
    }
}
