use std::sync::Arc;

use ash::vk;

use crate::rendering::Context;

pub struct Fence {
    context: Arc<Context>,
    handle: vk::Fence,
}

impl Drop for Fence {
    fn drop(&mut self) {
        println!("dropping fence");
        
        unsafe {
            self.context.device().destroy_fence(self.handle, None);
        }
    }
}

impl Fence {
    pub fn new(context: Arc<Context>, signaled: bool) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let mut fence_create_info = vk::FenceCreateInfo::default();
            if signaled {
                fence_create_info.flags = vk::FenceCreateFlags::SIGNALED;
            }
            
            let handle = context.device().create_fence(&fence_create_info, None)?;
            
            Ok(Arc::new(Self {
                context,
                handle,
            }))
        }
    }
}
