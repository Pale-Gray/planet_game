mod graphics_context;

use std::{sync::Arc, time::Duration};
use shaderc::ShaderKind;
use vulkano::{VulkanObject, command_buffer::{RenderingAttachmentInfo, RenderingInfo}, format::ClearValue, image::{ImageAspects, ImageLayout}, pipeline::{GraphicsPipeline, graphics::viewport::{Scissor, Viewport}}, render_pass::{AttachmentLoadOp, AttachmentStoreOp}, swapchain::{AcquireNextImageInfo, PresentInfo, SemaphorePresentInfo, SwapchainPresentInfo}, sync::{DependencyInfo, fence::Fence, semaphore::Semaphore}};
use winit::{application::ApplicationHandler, dpi::{PhysicalPosition, PhysicalSize}, event::WindowEvent, event_loop::ActiveEventLoop, window::{Window, WindowId}};
use crate::planet_app::graphics_context::GraphicsContext;

pub struct PlanetApp {
    window: Option<Arc<Window>>,
    graphics_context: Option<GraphicsContext>,
    graphics_pipeline: Option<Arc<GraphicsPipeline>>,
    fence: Option<Arc<Fence>>,
    semaphores: Option<Vec<Arc<Semaphore>>>,
    image_acquired_semaphore: Option<Arc<Semaphore>>,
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
            graphics_pipeline: None,
            fence: None,
            semaphores: None,
            image_acquired_semaphore: None,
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
            .with_position(window_position);
            
        self.window = Some(Arc::new(event_loop.create_window(window_attributes).unwrap()));
        
        // init stuff
        self.graphics_context = Some(GraphicsContext::new(self.window.as_mut().unwrap().clone()));
        let graphics_context = self.graphics_context.as_ref().unwrap();
        
        let vertex_shader_module = graphics_context.create_shader_module(ShaderKind::Vertex, "vert.glsl");
        let fragment_shader_module = graphics_context.create_shader_module(ShaderKind::Fragment, "frag.glsl");
        
        self.graphics_pipeline = Some(graphics_context.create_graphics_pipeline(vertex_shader_module, fragment_shader_module));
        let context = self.graphics_context.as_ref().unwrap();
        self.fence = Some(context.create_fence(true));
        self.semaphores = Some((0..context.swapchain().image_count()).map(|_| context.create_semaphore()).collect());
        self.image_acquired_semaphore = Some(context.create_semaphore());        
        // center window to primary monitor
        let window = self.window.as_ref().unwrap();
        window.set_visible(true);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent)
    {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            },
            WindowEvent::RedrawRequested => {
                let window = self.window.as_ref().unwrap();
            
                unsafe {
                    let context = self.graphics_context.as_mut().unwrap();
                
                    self.fence.as_ref().unwrap().wait(Some(Duration::MAX)).unwrap();
                    self.fence.as_ref().unwrap().reset().unwrap();
                    
                    let acquired_image = context.swapchain().acquire_next_image(&AcquireNextImageInfo {
                        semaphore: Some(self.image_acquired_semaphore.as_ref().unwrap().clone()),
                        timeout: None,
                        ..Default::default()
                    }).unwrap();
                    
                    let mut recording_command_buffer = context.create_recording_command_buffer();
                    recording_command_buffer
                        .pipeline_barrier(&DependencyInfo {
                            image_memory_barriers: [
                                context.general_image_memory_barrier(context.swapchain_image(acquired_image.image_index), ImageLayout::Undefined, ImageLayout::ColorAttachmentOptimal, ImageAspects::COLOR),
                                context.general_image_memory_barrier(context.depth_image(), ImageLayout::Undefined, ImageLayout::DepthAttachmentOptimal, ImageAspects::DEPTH),
                            ].into_iter().collect(),
                            ..Default::default()
                        }).unwrap()
                        .begin_rendering(&RenderingInfo {
                            render_area_extent: [window.inner_size().width, window.inner_size().height],
                            layer_count: 1,
                            color_attachments: vec![Some(RenderingAttachmentInfo {
                                load_op: AttachmentLoadOp::Clear,
                                store_op: AttachmentStoreOp::Store,
                                clear_value: Some(ClearValue::Float([0.5, 0.1, 0.75, 1.0])),
                                ..RenderingAttachmentInfo::image_view(context.swapchain_image_view(acquired_image.image_index))
                            })],
                            depth_attachment: Some(RenderingAttachmentInfo {
                                load_op: AttachmentLoadOp::Clear,
                                store_op: AttachmentStoreOp::DontCare,
                                clear_value: Some(ClearValue::Depth(1.0)),
                                ..RenderingAttachmentInfo::image_view(context.depth_image_view())
                            }),
                            ..Default::default()
                        }).unwrap()
                        .set_viewport(0, &[Viewport {
                            extent: [window.inner_size().width as f32, window.inner_size().height as f32],
                            offset: [0.0, 0.0],
                            depth_range: 0.0..=1.0,
                        }]).unwrap()
                        .set_scissor(0, &[Scissor {
                            extent: [window.inner_size().width, window.inner_size().height],
                            offset: [0, 0],
                        }]).unwrap()
                        .bind_pipeline_graphics(&self.graphics_pipeline.as_ref().unwrap().clone()).unwrap()
                        .end_rendering().unwrap()
                        .pipeline_barrier(&DependencyInfo {
                            image_memory_barriers: [
                                context.general_image_memory_barrier(context.swapchain_image(acquired_image.image_index), ImageLayout::ColorAttachmentOptimal, ImageLayout::PresentSrc, ImageAspects::COLOR),
                            ].into_iter().collect(),
                            ..Default::default()
                        }).unwrap();
                    
                    let command_buffer = recording_command_buffer.end().unwrap();
                    
                    context.graphics_queue().clone().with(|mut queue| {
                        let semaphore_submit_infos = [ash::vk::SemaphoreSubmitInfo::default()
                            .semaphore(self.image_acquired_semaphore.as_ref().unwrap().clone().handle())
                            .stage_mask(ash::vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)
                        ];
                        
                        let command_buffer_infos = [ash::vk::CommandBufferSubmitInfo::default()
                            .command_buffer(command_buffer.handle())
                        ];
                        
                        let signal_semaphore_infos = [ash::vk::SemaphoreSubmitInfo::default()
                            .semaphore(self.semaphores.as_ref().unwrap().get(acquired_image.image_index as usize).as_ref().unwrap().handle())
                            .stage_mask(ash::vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)
                        ];
                        
                        let submit_info = ash::vk::SubmitInfo2::default()
                            .wait_semaphore_infos(&semaphore_submit_infos)
                            .command_buffer_infos(&command_buffer_infos)
                            .signal_semaphore_infos(&signal_semaphore_infos);
                        
                        (context.device().clone().fns().v1_3.queue_submit2)(context.graphics_queue().clone().handle(), 1, &raw const submit_info, self.fence.as_ref().unwrap().handle()).result().unwrap();
                        
                        queue.present(&PresentInfo {
                            wait_semaphores: vec![SemaphorePresentInfo::new(self.semaphores.as_ref().unwrap().get(acquired_image.image_index as usize).unwrap().clone())],
                            swapchain_infos: vec![SwapchainPresentInfo::swapchain_image_index(context.swapchain().clone(), acquired_image.image_index)],
                            ..Default::default()
                        }).unwrap().next().unwrap().unwrap()
                    });
                }
                
                window.request_redraw();
            },
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                println!("{:?} was {:?}", event.physical_key, event.state);
            },
            _ => {}
        }
    }
}
