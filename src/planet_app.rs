mod graphics_context;
use std::sync::Arc;
use ash::{khr, vk};
use shaderc::ShaderKind;
use winit::{application::ApplicationHandler, dpi::{PhysicalPosition, PhysicalSize}, event::WindowEvent, event_loop::ActiveEventLoop, window::{Window, WindowId}};

use crate::planet_app::graphics_context::GraphicsContext;

pub struct PlanetApp {
    window: Option<Window>,
    graphics_context: Option<GraphicsContext>,
    fence: Option<vk::Fence>,
    semaphores: Option<Vec<vk::Semaphore>>,
    image_aqcuired_semaphore: Option<vk::Semaphore>,
    command_buffer: Option<vk::CommandBuffer>,
    vertex_shader_module: Option<vk::ShaderModule>,
    fragment_shader_module: Option<vk::ShaderModule>,
    graphics_pipeline: Option<vk::Pipeline>,
    pipeline_layout: Option<vk::PipelineLayout>,
}

impl Default for PlanetApp {
    fn default() -> Self {
        Self::new()
    }
}

impl PlanetApp {
    pub fn new() -> Self {
        Self {
            window: None,
            graphics_context: None,
            fence: None,
            semaphores: None,
            image_aqcuired_semaphore: None,
            command_buffer: None,
            vertex_shader_module: None,
            fragment_shader_module: None,
            graphics_pipeline: None,
            pipeline_layout: None,
        }
    }
}

impl ApplicationHandler for PlanetApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() { return; }

        let primary_monitor = event_loop.available_monitors().next().unwrap();
        let window_size = PhysicalSize::new(primary_monitor.size().width / 2, primary_monitor.size().height / 2);
        let window_position = PhysicalPosition::new(primary_monitor.position().x + (window_size.width / 2) as i32, primary_monitor.position().y + (window_size.height / 2) as i32);

        let window_attributes = Window::default_attributes()
            .with_visible(false)
            .with_resizable(true)
            .with_inner_size(window_size)
            .with_position(window_position)
            .with_title("Planet");
            
        self.window = Some(event_loop.create_window(window_attributes).unwrap());
        let window = self.window.as_ref().unwrap();
        
        let context = GraphicsContext::create_from_window(window);
        
        self.fence = Some(context.create_fence(true));
        self.image_aqcuired_semaphore = Some(context.create_semaphore());
        self.semaphores = Some(context.swapchain_images().iter().map(|_| { context.create_semaphore() }).collect());
        self.command_buffer = Some(context.create_command_buffer());
        
        self.vertex_shader_module = Some(context.create_shader_module_from_file(ShaderKind::Vertex, "vert.glsl"));
        self.fragment_shader_module = Some(context.create_shader_module_from_file(ShaderKind::Fragment, "frag.glsl"));
        
        let (graphics_pipeline, pipeline_layout) = context.create_basic_graphics_pipeline(self.vertex_shader_module.unwrap(), self.fragment_shader_module.unwrap());
        self.graphics_pipeline = Some(graphics_pipeline);
        self.pipeline_layout = Some(pipeline_layout);
        
        self.graphics_context = Some(context);
        window.set_visible(true);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent)
    {
        match event {
            WindowEvent::CloseRequested => {
                unsafe {
                    let context = self.graphics_context.as_mut().unwrap();
                    let device = context.device();
                    
                    device.device_wait_idle().unwrap();
                    device.destroy_fence(self.fence.unwrap(), None);
                    device.destroy_semaphore(self.image_aqcuired_semaphore.unwrap(), None);
                    for semaphore in self.semaphores.as_ref().unwrap() {
                        device.destroy_semaphore(*semaphore, None);
                    }
                    
                    device.destroy_shader_module(self.vertex_shader_module.unwrap(), None);
                    device.destroy_shader_module(self.fragment_shader_module.unwrap(), None);
                    device.destroy_pipeline_layout(self.pipeline_layout.unwrap(), None);
                    device.destroy_pipeline(self.graphics_pipeline.unwrap(), None);
                    
                    context.destroy();
                }
                
                event_loop.exit();
            },
            WindowEvent::RedrawRequested => {
                if event_loop.exiting() { return; }
            
                unsafe {
                    let window = self.window.as_ref().unwrap();
                
                    let context = self.graphics_context.as_ref().unwrap();
                    let device = context.device();
                    
                    device.wait_for_fences(&[self.fence.unwrap()], true, u64::MAX).unwrap();
                    device.reset_fences(&[self.fence.unwrap()]).unwrap();
                    
                    let swapchain_device = khr::swapchain::Device::new(context.instance(), device);
                    let (image_index, _) = swapchain_device.acquire_next_image(*context.swapchain(), u64::MAX, self.image_aqcuired_semaphore.unwrap(), vk::Fence::null()).unwrap();
                    
                    let command_buffer = self.command_buffer.unwrap();
                    device.reset_command_buffer(command_buffer, vk::CommandBufferResetFlags::empty()).unwrap();
                    
                    let command_buffer_begin_info = vk::CommandBufferBeginInfo::default()
                        .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
                    
                    device.begin_command_buffer(command_buffer, &command_buffer_begin_info).unwrap();
                    
                    let image_memory_barriers = [
                        context.create_general_image_memory_barrier(*context.swapchain_images().get(image_index as usize).unwrap(), vk::ImageAspectFlags::COLOR, vk::ImageLayout::UNDEFINED, vk::ImageLayout::ATTACHMENT_OPTIMAL),
                        context.create_general_image_memory_barrier(*context.depth_image(), vk::ImageAspectFlags::DEPTH, vk::ImageLayout::UNDEFINED, vk::ImageLayout::ATTACHMENT_OPTIMAL),
                    ];
                    
                    let dependency_info = vk::DependencyInfo::default()
                        .image_memory_barriers(&image_memory_barriers);
                    
                    device.cmd_pipeline_barrier2(command_buffer, &dependency_info);
                    
                    let color_attachment_infos = [
                        vk::RenderingAttachmentInfo::default()
                            .image_view(*context.swapchain_image_views().get(image_index as usize).unwrap())
                            .image_layout(vk::ImageLayout::ATTACHMENT_OPTIMAL)
                            .load_op(vk::AttachmentLoadOp::CLEAR)
                            .store_op(vk::AttachmentStoreOp::STORE)
                            .clear_value(vk::ClearValue {
                                color: vk::ClearColorValue {
                                    float32: [0.25, 0.1, 0.5, 1.0]
                                }
                            }),
                    ];
                    
                    let depth_attachment_info = vk::RenderingAttachmentInfo::default()
                        .image_view(*context.depth_image_view())
                        .image_layout(vk::ImageLayout::ATTACHMENT_OPTIMAL)
                        .load_op(vk::AttachmentLoadOp::CLEAR)
                        .store_op(vk::AttachmentStoreOp::DONT_CARE)
                        .clear_value(vk::ClearValue {
                            depth_stencil: vk::ClearDepthStencilValue {
                                depth: 1.0,
                                stencil: 0,
                            }
                        });
                    
                    let rendering_info = vk::RenderingInfo::default()
                        .render_area(vk::Rect2D::default()
                            .extent(vk::Extent2D::default()
                                .width(window.inner_size().width)
                                .height(window.inner_size().height)))
                        .layer_count(1)
                        .color_attachments(&color_attachment_infos)
                        .depth_attachment(&depth_attachment_info);
                    
                    device.cmd_begin_rendering(command_buffer, &rendering_info);
                    
                    let viewports = [
                        vk::Viewport::default()
                            .width(window.inner_size().width as f32)
                            .height(window.inner_size().height as f32)
                            .min_depth(0.0)
                            .max_depth(1.0)
                    ];
                    
                    device.cmd_set_viewport(command_buffer, 0, &viewports);
                    
                    let scissors = [
                        vk::Rect2D::default()
                            .extent(vk::Extent2D::default()
                                .width(window.inner_size().width)
                                .height(window.inner_size().height)
                            ),
                    ];
                    
                    device.cmd_set_scissor(command_buffer, 0, &scissors);
                    
                    device.cmd_bind_pipeline(command_buffer, vk::PipelineBindPoint::GRAPHICS, self.graphics_pipeline.unwrap());
                    device.cmd_end_rendering(command_buffer);
                    
                    let image_memory_barriers = [
                        context.create_general_image_memory_barrier(*context.swapchain_images().get(image_index as usize).unwrap(), vk::ImageAspectFlags::COLOR, vk::ImageLayout::ATTACHMENT_OPTIMAL, vk::ImageLayout::PRESENT_SRC_KHR),
                    ];
                    
                    let dependency_info = vk::DependencyInfo::default()
                        .image_memory_barriers(&image_memory_barriers);
                    
                    device.cmd_pipeline_barrier2(command_buffer, &dependency_info);
                    device.end_command_buffer(command_buffer).unwrap();
                    
                    let wait_semaphore_infos = [
                        vk::SemaphoreSubmitInfo::default()
                            .semaphore(self.image_aqcuired_semaphore.unwrap())
                            .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)
                    ];
                    
                    let command_buffer_submit_infos = [
                        vk::CommandBufferSubmitInfo::default()
                            .command_buffer(command_buffer)
                    ];
                    
                    let signal_semaphore_infos = [
                        vk::SemaphoreSubmitInfo::default()
                            .semaphore(*self.semaphores.as_ref().unwrap().get(image_index as usize).unwrap())
                            .stage_mask(vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)
                    ];
                    
                    let submit_infos = [
                        vk::SubmitInfo2::default()
                            .wait_semaphore_infos(&wait_semaphore_infos)
                            .command_buffer_infos(&command_buffer_submit_infos)
                            .signal_semaphore_infos(&signal_semaphore_infos),
                    ];
                    
                    device.queue_submit2(*context.graphics_queue(), &submit_infos, *self.fence.as_ref().unwrap()).unwrap();
                    
                    let wait_semaphores = [*self.semaphores.as_ref().unwrap().get(image_index as usize).unwrap()];
                    let swapchains = [*context.swapchain()];
                    let image_indices = [image_index];
                    
                    let present_info = vk::PresentInfoKHR::default()
                        .wait_semaphores(&wait_semaphores)
                        .swapchains(&swapchains)
                        .image_indices(&image_indices);
                    
                    swapchain_device.queue_present(*context.graphics_queue(), &present_info).unwrap();
                    
                    window.request_redraw();
                }
            },
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                println!("{:?} was {:?}", event.physical_key, event.state);
            },
            _ => {}
        }
    }
}
