use std::sync::Arc;

use glam::Vec2;
use shaderc::ShaderKind;

use crate::{rendering::{Context, LinearRendergraph, vulkan::{GraphicsPipeline, ShaderModule, Swapchain}}, sdl};

struct Rect {
    position: Vec2,
    size: Vec2,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            position: Vec2::new(x, y),
            size: Vec2::new(width, height),
        }
    }
}

struct ShaderData {
    
}

pub struct PlanetGame {
    swapchain: Arc<Swapchain>,
    graphics_context: Arc<Context>,
    linear_rendergraph: LinearRendergraph,
    graphics_pipeline: Arc<GraphicsPipeline>,
    window: sdl::Window,
    sdl_context: sdl::Context,
}

impl PlanetGame {
    pub fn new() -> Self {
        let sdl_context = sdl::Context::new(sdl::InitFlags::VIDEO).expect("failed to create SDL context");
        let primary_display = sdl_context.get_primary_display().unwrap();
        let sdl::Rect { x, y, w, h } = primary_display.rect().unwrap();
        
        let window = sdl_context.create_window("Planet Game", w / 2, h / 2, sdl::WindowFlags::RESIZABLE | sdl::WindowFlags::VULKAN | sdl::WindowFlags::HIDDEN).expect("failed to create SDL window");
        let graphics_context = Context::from_window(&window).unwrap();
        let swapchain = Swapchain::new(graphics_context.clone()).unwrap();
        let linear_rendergraph = LinearRendergraph::new(graphics_context.clone(), swapchain.clone());
        
        let shader_modules = [
            ShaderModule::new(graphics_context.clone(), ShaderKind::Vertex, "vert.glsl").unwrap(),
            ShaderModule::new(graphics_context.clone(), ShaderKind::Fragment, "frag.glsl").unwrap(),
        ];
        
        let graphics_pipeline = GraphicsPipeline::basic(graphics_context.clone(), &shader_modules, &[], &[swapchain.image_format()], swapchain.depth_format()).unwrap();
        
        window.set_visible(true).unwrap();
        
        Self {
            sdl_context,
            window,
            graphics_context,
            swapchain,
            linear_rendergraph,
            graphics_pipeline
        }
    }
    
    pub fn run(&mut self) {
        let mut running = true;
        while running {
            let (window_width, window_height) = self.window.pixel_size().unwrap();
            let (window_width, window_height) = (window_width as f32, window_height as f32);
            
            for event in self.sdl_context.events() {
                if let sdl::Event::Quit { event_type: _, timestamp: _ } = event {
                    println!("quitting game");
                    running = false;
                }
            }
            
            self.linear_rendergraph
                .start()
                .with_pass(None, |pass| {
                    pass
                        .bind_graphics_pipeline(&self.graphics_pipeline)
                        .set_scissor(window_width, window_height)
                        .set_viewport(window_width, window_height, 0.0, 1.0)
                        .clear_color_attachment(0, 0.20, 0.15, 0.65, 1.0)
                        .draw(3, 1);
                })
                .end()
                .present();
        }
    }
}
