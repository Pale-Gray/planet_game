use std::sync::Arc;

use ash::vk;

use crate::rendering::Context;

pub struct CommandBuffer {
    context: Arc<Context>,
    handle: vk::CommandBuffer,
}

impl Drop for CommandBuffer {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping command buffer");

        unsafe {
            self.context
                .device()
                .free_command_buffers(*self.context.command_pool(), &[self.handle]);
        }
    }
}

impl CommandBuffer {
    pub fn new(context: Arc<Context>) -> Result<Arc<Self>, vk::Result> {
        unsafe {
            let command_buffer_allocate_info = vk::CommandBufferAllocateInfo::default()
                .command_pool(*context.command_pool())
                .command_buffer_count(1);

            let handle = *context
                .device()
                .allocate_command_buffers(&command_buffer_allocate_info)?
                .first()
                .unwrap();

            Ok(Arc::new(Self { context, handle }))
        }
    }

    pub fn begin(self: &Arc<Self>) -> Result<&Arc<Self>, vk::Result> {
        let begin_info = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

        unsafe {
            self.context
                .device()
                .begin_command_buffer(self.handle, &begin_info)?;
        }

        Ok(self)
    }

    pub fn end(self: &Arc<Self>) -> Result<&Arc<Self>, vk::Result> {
        unsafe {
            self.context.device().end_command_buffer(self.handle)?;
        }

        Ok(self)
    }

    pub fn handle(&self) -> &vk::CommandBuffer {
        &self.handle
    }
}
