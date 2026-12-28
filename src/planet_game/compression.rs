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

    pub fn set(&mut self, element_index: usize, value: u16) {}
}
