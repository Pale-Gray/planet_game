use std::sync::Arc;

use ash::vk;

pub struct Queue {
    handle: vk::Queue,
    queue_family_index: u32,
}

impl Queue {
    pub fn new(handle: vk::Queue, queue_family_index: u32) -> Arc<Self> {
        Arc::new(Self {
            handle,
            queue_family_index
        })
    }
    
    pub fn handle(&self) -> &vk::Queue {
        &self.handle
    }
    
    pub fn queue_family_index(&self) -> u32 {
        self.queue_family_index
    }
}
