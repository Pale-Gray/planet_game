use std::sync::Arc;

use ash::vk;

use crate::rendering::Context;

pub struct CommandBuffer {
    handle: vk::CommandBuffer,
}

impl CommandBuffer {
    pub fn new(context: &Arc<Context>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let command_buffer_allocate_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(*context.command_pool())
            .command_buffer_count(1);
        
            let handle = *context.device().allocate_command_buffers(&command_buffer_allocate_info)?.first().unwrap();
            
            Ok(Arc::new(Self {
                handle,
            }))
        }
    }
}
