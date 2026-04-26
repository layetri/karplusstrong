pub struct Buffer {
    pub data: Vec<i16>,
    size: usize,
    position: usize,
}

impl Buffer {
    pub fn new(size: usize) -> Self {
        Buffer {
            data: vec![0; size],
            size,
            position: 0,
        }
    }

    pub fn write(&mut self, sample: i16) {
        self.data[self.position] = sample;
    }

    pub fn write_ahead(&mut self, sample: i16, places: usize) {
        let pos = (self.position + places) % self.size;
        self.data[pos] = sample;
    }

    pub fn get_position(&self) -> usize {
        self.position
    }

    pub fn get_size(&self) -> usize {
        self.size
    }

    pub fn tick(&mut self) {
        self.position = (self.position + 1) % self.size;
    }

    pub fn get_sample(&self, sample_position: isize) -> i16 {
        let s = self.size as isize;
        let p = ((sample_position % s) + s) % s;
        self.data[p as usize]
    }

    pub fn get_current_sample(&self) -> i16 {
        self.data[self.position]
    }

    pub fn read_ahead(&self, places: usize) -> i16 {
        let pos = (self.position + places) % self.size;
        self.data[pos]
    }
}

impl std::ops::Index<usize> for Buffer {
    type Output = i16;

    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl std::ops::IndexMut<usize> for Buffer {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}
