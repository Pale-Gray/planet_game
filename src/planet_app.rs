use std::{ptr::without_provenance, sync::Arc};

use ash::{khr, vk};
use winit::{application::ApplicationHandler, dpi::{PhysicalPosition, PhysicalSize}, event::WindowEvent, event_loop::ActiveEventLoop, raw_window_handle::HasDisplayHandle, window::{Window, WindowId}};

use crate::rendering::{Context, LinearRendergraph, vulkan::{Buffer, Fence, GraphicsPipeline, Image, ImageDescriptorSet, ImageView, Semaphore, ShaderModule, Swapchain}};
pub struct PlanetApp {
    window: Option<Arc<Window>>,
    context: Option<Arc<Context>>,
    swapchain: Option<Arc<Swapchain>>,
    linear_rendergraph: Option<LinearRendergraph>,
    graphics_pipeline: Option<Arc<GraphicsPipeline>>,
    post_process_graphics_pipeline: Option<Arc<GraphicsPipeline>>,
    image: Option<Arc<Image>>,
    image_view: Option<Arc<ImageView>>,
    image_descriptor_set: Option<Arc<ImageDescriptorSet>>,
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
            context: None,
            swapchain: None,
            graphics_pipeline: None,
            post_process_graphics_pipeline: None,
            linear_rendergraph: None,
            image: None,
            image_view: None,
            image_descriptor_set: None,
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
        
        self.window = Some(Arc::new(event_loop.create_window(window_attributes).unwrap()));
        let window = self.window.as_ref().unwrap();
        
        self.context = Some(Context::from_window(window.clone()).unwrap());
        let context = self.context.as_ref().unwrap();
        
        self.swapchain = Some(Swapchain::new(context.clone()).unwrap());
        let swapchain = self.swapchain.as_ref().unwrap();
        
        let shader_modules = [
            ShaderModule::new(context.clone(), shaderc::ShaderKind::Vertex, "vert.glsl").unwrap(),
            ShaderModule::new(context.clone(), shaderc::ShaderKind::Fragment, "frag.glsl").unwrap(),
        ];
        
        self.linear_rendergraph = Some(LinearRendergraph::new(context.clone(), swapchain.clone()));
        
        self.image = Some(Image::new(context.clone(), vk::Format::R8G8B8A8_SRGB, window.inner_size().width, window.inner_size().height).unwrap());
        self.image_view = Some(ImageView::new(context.clone(), self.image.as_ref().unwrap()).unwrap());
        
        self.image_descriptor_set = Some(ImageDescriptorSet::builder(context.clone())
            .add_image("image1", self.image.as_ref().unwrap())
            .build()
            .unwrap());
        
        self.graphics_pipeline = Some(GraphicsPipeline::basic(context.clone(), &shader_modules, &[*self.image_descriptor_set.as_ref().unwrap().layout()], &[swapchain.image_format()], swapchain.depth_format()).unwrap());
        
        let shader_modules = [
            ShaderModule::new(context.clone(), shaderc::ShaderKind::Vertex, "post_process.vert").unwrap(),
            ShaderModule::new(context.clone(), shaderc::ShaderKind::Fragment, "post_process.frag").unwrap(),
        ];
        
        self.post_process_graphics_pipeline = Some(GraphicsPipeline::basic(context.clone(), &shader_modules, &[*self.image_descriptor_set.as_ref().unwrap().layout()], &[self.image.as_ref().unwrap().format()], swapchain.depth_format()).unwrap());
        
        let buffer = Buffer::from_slice(context.clone(), &[0u64; 24]).unwrap();
        buffer.update(0, &[1u64; 24]);
        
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
                let window_width = window.inner_size().width as f32;
                let window_height = window.inner_size().height as f32;
                
                let linear_rendergraph = self.linear_rendergraph.as_mut().unwrap();
                linear_rendergraph
                    .start()
                    .with_pass(Some(vec![self.image_view.as_ref().unwrap()]), |pass| {
                        pass
                            .bind_graphics_pipeline(self.graphics_pipeline.as_ref().unwrap())
                            .transfer_image_layout(self.image.as_ref().unwrap(), self.image_view.as_ref().unwrap(), vk::ImageLayout::GENERAL)
                            .set_viewport(window_width, window_height, 0.0, 1.0)
                            .set_scissor(window_width, window_height)
                            .clear_color_attachment(0, 0.20f32.powf(1.0 / 2.2), 0.15f32.powf(1.0 / 2.2), 0.65f32.powf(1.0 / 2.2), 1.0)
                            .draw(3, 1);
                    })
                    .with_pass(None, |pass| {
                        pass
                            .bind_graphics_pipeline(self.post_process_graphics_pipeline.as_ref().unwrap())
                            .set_viewport(window_width, window_height, 0.0, 1.0)
                            .set_scissor(window_width, window_height)
                            .clear_color_attachment(0, 1.0, 1.0, 1.0, 1.0)
                            .bind_image_descriptor_set(self.image_descriptor_set.as_ref().unwrap(), self.post_process_graphics_pipeline.as_ref().unwrap())
                            .draw(3, 1);
                    })
                    .end()
                    .present();
                
                window.request_redraw();
            },
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                println!("{:?} was {:?}", event.physical_key, event.state);
            },
            _ => {}
        }
    }
}
