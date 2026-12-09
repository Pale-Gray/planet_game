use std::{cell::RefCell, sync::Arc};

use ash::{khr, vk};

use crate::rendering::{Context, vulkan::{CommandBuffer, Fence, Image, ImageView, Semaphore, Swapchain}};

#[derive(Clone)]
pub struct LinearRendergraph {
    context: Arc<Context>,
    swapchain: Arc<Swapchain>,
    fence: Arc<Fence>,
    image_acquired_semaphore: Arc<Semaphore>,
    render_complete_semaphores: Vec<Arc<Semaphore>>,
    command_buffer: Arc<CommandBuffer>,
    acquired_image_index: usize,
}

impl Drop for LinearRendergraph {
    fn drop(&mut self) {
        unsafe {
            self.context.device().device_wait_idle().unwrap();
        }
    }
}

impl LinearRendergraph {
    pub fn new(context: Arc<Context>, swapchain: Arc<Swapchain>) -> Self {
        let fence = Fence::new(context.clone(), true).unwrap();
        let image_acquired_semaphore = Semaphore::new(context.clone()).unwrap();
        let render_complete_semaphores = (0..swapchain.image_count()).map(|_| Semaphore::new(context.clone()).unwrap()).collect();
        let command_buffer = CommandBuffer::new(context.clone()).unwrap();
        
        Self {
            context,
            swapchain,
            fence,
            image_acquired_semaphore,
            render_complete_semaphores,
            command_buffer,
            acquired_image_index: 0,
        }
    }
    
    pub fn start(&mut self) -> &mut Self {
        self.fence.wait().unwrap();
        self.fence.reset().unwrap();
        
        unsafe {
            let swapchain_device = khr::swapchain::Device::new(self.context.instance(), self.context.device());
            
            self.acquired_image_index = swapchain_device.acquire_next_image(*self.swapchain.handle(), u64::MAX, *self.image_acquired_semaphore.handle(), vk::Fence::null()).unwrap().0 as usize;
        
            let command_buffer_begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            
            self.context.device().begin_command_buffer(*self.command_buffer.handle(), &command_buffer_begin_info).unwrap();
            
            let image_memory_barriers = [
                general_image_memory_barrier(self.swapchain.image(self.acquired_image_index).unwrap(), self.swapchain.image_view(self.acquired_image_index).unwrap(), vk::ImageLayout::UNDEFINED, vk::ImageLayout::ATTACHMENT_OPTIMAL),
                general_image_memory_barrier(self.swapchain.depth_image(), self.swapchain.depth_image_view(), vk::ImageLayout::UNDEFINED, vk::ImageLayout::ATTACHMENT_OPTIMAL),
            ];
            
            let dependency_info = vk::DependencyInfo::default()
                .image_memory_barriers(&image_memory_barriers);
            
            self.context.device().cmd_pipeline_barrier2(*self.command_buffer.handle(), &dependency_info);
        }
        
        self
    }
    
    pub fn end(&mut self) -> &mut Self {
        unsafe {
            let image_memory_barriers = [
                general_image_memory_barrier(self.swapchain.image(self.acquired_image_index).unwrap(), self.swapchain.image_view(self.acquired_image_index).unwrap(), vk::ImageLayout::ATTACHMENT_OPTIMAL, vk::ImageLayout::PRESENT_SRC_KHR),
            ];
            
            let dependency_info = vk::DependencyInfo::default()
                .image_memory_barriers(&image_memory_barriers);
            
            self.context.device().cmd_pipeline_barrier2(*self.command_buffer.handle(), &dependency_info);
            
            self.context.device().end_command_buffer(*self.command_buffer.handle()).unwrap();
            
            let wait_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(*self.image_acquired_semaphore.handle())
                .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];
            
            let submit_infos = [vk::CommandBufferSubmitInfo::default()
                .command_buffer(*self.command_buffer.handle())];
            
            let signal_semaphore_infos = [vk::SemaphoreSubmitInfo::default()
                .semaphore(*self.render_complete_semaphores.get(self.acquired_image_index).unwrap().handle())
                .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];
            
            let submit_info = vk::SubmitInfo2::default()
                .wait_semaphore_infos(&wait_semaphore_infos)
                .command_buffer_infos(&submit_infos)
                .signal_semaphore_infos(&signal_semaphore_infos);
            
            self.context.device().queue_submit2(*self.context.graphics_queue().handle(), &[submit_info], *self.fence.handle()).unwrap();
        }
        
        self
    }
    
    pub fn present(&mut self) -> &mut Self {
        unsafe {
            let wait_semaphores = [
                *self.render_complete_semaphores.get(self.acquired_image_index).unwrap().handle()
            ];
            
            let swapchains = [
                *self.swapchain.handle()
            ];
            
            let image_indices = [
                self.acquired_image_index as u32,
            ];
        
            let present_info = vk::PresentInfoKHR::default()
                .wait_semaphores(&wait_semaphores)
                .swapchains(&swapchains)
                .image_indices(&image_indices);
            
            let swapchain_device = khr::swapchain::Device::new(self.context.instance(), self.context.device());
            swapchain_device.queue_present(*self.context.graphics_queue().handle(), &present_info).unwrap();
        }
        
        self
    }
}

fn general_image_memory_barrier<'a>(image: &Arc<Image>, image_view: &Arc<ImageView>, old_layout: vk::ImageLayout, new_layout: vk::ImageLayout) -> vk::ImageMemoryBarrier2<'a> {
    vk::ImageMemoryBarrier2::default()
        .src_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .src_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .dst_stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
        .dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)
        .old_layout(old_layout)
        .new_layout(new_layout)
        .image(*image.handle())
        .subresource_range(image_view.subresource_range())
}
