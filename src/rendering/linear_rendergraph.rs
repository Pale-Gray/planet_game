pub struct LinearRendergraph {
    foo: i64,
}

impl Default for LinearRendergraph {
    fn default() -> Self {
        Self::new()
    }
}

impl LinearRendergraph {
    pub fn new() -> Self {
        Self {
            foo: 64,
        }
    }
    
    pub fn with_pass(mut self) -> Self {
        self.foo = 64;
        
        self
    }
}
