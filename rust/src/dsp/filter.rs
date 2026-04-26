use crate::io::buffer::Buffer;

pub trait Filter {
    fn process(&mut self, input: &Buffer, output: &mut Buffer) -> i16;
    fn tick(&mut self);
    fn set_frequency(&mut self, frequency: f32);
    fn set_delay_time(&mut self, delay_time: usize);
}
