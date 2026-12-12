use std::sync::Arc;

use ash::vk;

pub struct Instance {
    handle: ash::Instance,
}

impl Drop for Instance {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping instance");
        
        unsafe {
            self.handle.destroy_instance(None);
        }
    }
}

impl Instance {
    pub fn new(entry: &ash::Entry, instance_create_info: &vk::InstanceCreateInfo) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let handle = entry.create_instance(instance_create_info, None)?;
            
            Ok(Arc::new(Self {
                handle
            }))
        }
    }
    
    pub fn handle(&self) -> &ash::Instance {
        &self.handle
    }
}
