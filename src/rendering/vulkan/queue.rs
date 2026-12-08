use std::sync::Arc;

use ash::vk;

pub struct Queue {
    handle: vk::Queue,
    family_index: u32,
}

impl Queue {
    pub fn new(device: &ash::Device, family_index: u32) -> Arc<Self> {
        unsafe {
            let handle = device.get_device_queue(family_index, 0);
                    
            Arc::new(Self {
                handle,
                family_index,
            })
        }
    } 
    
    pub fn handle(&self) -> &vk::Queue {
        &self.handle
    }
    
    pub fn family_index(&self) -> u32 {
        self.family_index
    }
}
