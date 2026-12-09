use std::sync::Arc;

use ash::vk;

use crate::rendering::Context;

pub struct CommandBuffer {
    context: Arc<Context>,
    handle: vk::CommandBuffer,
}

impl Drop for CommandBuffer {
    fn drop(&mut self) {
        println!("dropping command buffer");
        
        unsafe {
            self.context.device().free_command_buffers(*self.context.command_pool(), &[self.handle]);
        }
    }
}

impl CommandBuffer {
    pub fn new(context: Arc<Context>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let command_buffer_allocate_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(*context.command_pool())
            .command_buffer_count(1);
        
            let handle = *context.device().allocate_command_buffers(&command_buffer_allocate_info)?.first().unwrap();
            
            Ok(Arc::new(Self {
                context,
                handle,
            }))
        }
    }
    
    pub fn handle(&self) -> &vk::CommandBuffer {
        &self.handle
    }
}
