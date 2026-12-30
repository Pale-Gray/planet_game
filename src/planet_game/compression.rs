pub struct PackedVec {
    element_count: usize,
    bit_size: usize,
    data: Vec<u16>,
}

impl PackedVec {
    pub fn new(element_count: usize, bit_size: usize) -> Self {
        Self {
            element_count,
            bit_size,
            data: Vec::new(),
        }
    }

    pub fn resize(&mut self, bit_size: usize) {
        let mut new_vec = PackedVec::new(self.element_count, bit_size);

        for index in 0..self.element_count {
            new_vec.set(index as usize, self.get(index).unwrap_or(0));
        }

        self.element_count = new_vec.element_count;
        self.bit_size = bit_size;
        self.data = new_vec.data;
    }

    pub fn remove(&mut self, element_index: usize) {
        self.set(element_index, 0);
    }

    pub fn set(&mut self, element_index: usize, value: u16) {
        self.ensure_allocated();

        let index = ((element_index * self.bit_size) as f32 / u16::BITS as f32).floor() as usize;

        let left = self.data.get(index).copied().unwrap();
        let right = self.data.get(index + 1).copied().unwrap_or(0);

        let value = (value as u32) << (u32::BITS as usize - self.bit_size);
        let mut left_right_combined = ((left as u32) << u16::BITS) | right as u32;
        let mask = (u32::MAX >> self.bit_size) ^ u32::MAX;

        let shift = (element_index * self.bit_size) & (u16::BITS as usize - 1);
        left_right_combined &= (mask >> shift) ^ u32::MAX;
        left_right_combined |= value >> shift;

        self.data[index] = (left_right_combined >> u16::BITS) as u16;
        if let Some(value) = self.data.get_mut(index + 1) {
            *value = left_right_combined as u16;
        }
    }

    pub fn get(&self, element_index: usize) -> Option<u16> {
        let index = ((element_index * self.bit_size) as f32 / u16::BITS as f32).floor() as usize;

        let left = self.data.get(index).copied()?;
        let right = self.data.get(index + 1).copied().unwrap_or(0);
        let mut left_right_combined = ((left as u32) << u16::BITS) | right as u32;
        let mask = (u32::MAX >> self.bit_size) ^ u32::MAX;

        let shift = (element_index * self.bit_size) & (u16::BITS as usize - 1);
        left_right_combined &= mask >> shift;
        left_right_combined <<= shift;

        Some((left_right_combined >> (u32::BITS as usize - self.bit_size)) as u16)
    }

    fn ensure_allocated(&mut self) {
        let size =
            ((self.bit_size as f32 / u16::BITS as f32) * self.element_count as f32).ceil() as usize;

        self.data.resize(size, 0);
    }
}

pub struct Palette<T: PartialEq> {
    values: Vec<T>,
    data: PackedVec,
    bit_size: usize,
}

impl<T: PartialEq> Palette<T> {
    pub fn new(element_count: usize) -> Self {
        Self {
            values: Vec::new(),
            data: PackedVec::new(element_count, 1),
            bit_size: 1,
        }
    }

    pub fn remove(&mut self, index: usize) {
        self.data.remove(index);
    }

    pub fn set(&mut self, index: usize, value: T) {
        if let Some((idx, _)) = self
            .values
            .iter()
            .enumerate()
            .find(|&(_, val)| *val == value)
        {
            self.data.set(index, (idx + 1) as u16);
        } else {
            self.values.push(value);

            if self.values.len().bit_width() as usize > self.bit_size {
                self.bit_size += 1;
                self.data.resize(self.bit_size);
            }

            self.data.set(index, self.values.len() as u16);
        }
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        let index = self.data.get(index).unwrap_or(0) as usize;

        if index == 0 {
            None
        } else {
            self.values.get(index - 1)
        }
    }
}
