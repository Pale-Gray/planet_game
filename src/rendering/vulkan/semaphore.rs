use std::sync::Arc;

use ash::vk;

use crate::rendering::Context;

pub struct Semaphore {
    context: Arc<Context>,
    handle: vk::Semaphore,
}

impl Drop for Semaphore {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping semaphore");
        
        unsafe {
            self.context.device().destroy_semaphore(self.handle, None);
        }
    }
}

impl Semaphore {
    pub fn new(context: Arc<Context>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let semaphore_create_info = vk::SemaphoreCreateInfo::default();
            
            let handle = context.device().create_semaphore(&semaphore_create_info, None)?;
            
            Ok(Arc::new(Self {
                context,
                handle,
            }))
        }
    }
    
    pub fn handle(&self) -> &vk::Semaphore {
        &self.handle
    }
}
