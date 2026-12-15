use std::sync::Arc;

use ash::vk;
use glam::{Mat4, Vec2, camera};
use shaderc::ShaderKind;

use crate::{
    rendering::{
        Context, LinearRendergraph,
        vulkan::{Buffer, GraphicsPipeline, ShaderModule, Swapchain},
    },
    sdl::{self, KeyName},
};

#[repr(C)]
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

#[repr(C, packed)]
struct ShaderData {
    rects: vk::DeviceAddress,
    projection_matrix: Mat4,
}

impl ShaderData {
    pub fn new(rects: vk::DeviceAddress, projection_matrix: Mat4) -> Self {
        Self {
            rects,
            projection_matrix,
        }
    }
}

pub struct PlanetGame {
    swapchain: Arc<Swapchain>,
    graphics_context: Arc<Context>,
    linear_rendergraph: LinearRendergraph,
    graphics_pipeline: Arc<GraphicsPipeline>,
    window: sdl::Window,
    sdl_context: sdl::Context,
    shader_data_buffer: Arc<Buffer<ShaderData>>,
    rect_data_buffer: Arc<Buffer<Rect>>,
}

impl PlanetGame {
    pub fn new() -> Self {
        let sdl_context =
            sdl::Context::new(sdl::InitFlags::VIDEO).expect("failed to create SDL context");
        let primary_display = sdl_context.get_primary_display().unwrap();
        let sdl::Rect { x: _, y: _, w, h } = primary_display.rect().unwrap();

        let window = sdl_context
            .create_window(
                "Planet Game",
                w / 2,
                h / 2,
                sdl::WindowFlags::RESIZABLE | sdl::WindowFlags::VULKAN,
            )
            .expect("failed to create SDL window");
        let graphics_context = Context::from_window(&window).unwrap();
        let swapchain = Swapchain::new(graphics_context.clone()).unwrap();
        let linear_rendergraph =
            LinearRendergraph::new(graphics_context.clone(), swapchain.clone());

        let shader_modules = [
            ShaderModule::new(
                graphics_context.clone(),
                ShaderKind::Vertex,
                ["some", "path", "to", "file.txt"].iter().collect(),
            )
            .unwrap(),
            ShaderModule::new(
                graphics_context.clone(),
                ShaderKind::Fragment,
                "frag.glsl".into(),
            )
            .unwrap(),
        ];

        let graphics_pipeline = GraphicsPipeline::builder(graphics_context.clone())
            .with_push_constant_range(vk::ShaderStageFlags::VERTEX, size_of::<u64>())
            .with_shader_module(shader_modules[0].clone())
            .with_shader_module(shader_modules[1].clone())
            .with_viewport_count(1)
            .with_scissor_count(1)
            .with_dynamic_state(vk::DynamicState::SCISSOR)
            .with_dynamic_state(vk::DynamicState::VIEWPORT)
            .with_color_attachment_format(swapchain.image_format())
            .with_depth_attachment_format(swapchain.depth_format())
            .with_depth_state(true, true, vk::CompareOp::LESS_OR_EQUAL)
            .with_cull_mode(vk::CullModeFlags::BACK)
            .with_line_width(1.0)
            .with_front_face(vk::FrontFace::CLOCKWISE)
            .build()
            .unwrap();

        let rects = [Rect::new(0.0, 0.0, 50.0, 50.0)];

        let rect_data_buffer = Buffer::from_slice(graphics_context.clone(), &rects).unwrap();

        let datas = [ShaderData::new(
            rect_data_buffer.device_address(),
            camera::lh::proj::vulkan::orthographic(0.0, w as f32, h as f32, 0.0, 0.0, 100.0),
        )];

        let shader_data_buffer = Buffer::from_slice(graphics_context.clone(), &datas).unwrap();

        window.set_visible(true).unwrap();

        Self {
            sdl_context,
            window,
            graphics_context,
            swapchain,
            linear_rendergraph,
            graphics_pipeline,
            shader_data_buffer,
            rect_data_buffer,
        }
    }

    pub fn run(&mut self) {
        let mut running = true;
        while running {
            let (window_width, window_height) = self.window.pixel_size().unwrap();
            let (window_width, window_height) = (window_width as f32, window_height as f32);

            for event in self.sdl_context.events() {
                match event {
                    sdl::Event::Quit {
                        event_type: _,
                        timestamp: _,
                    } => {
                        println!("quitting game");
                        running = false;
                    }
                    sdl::Event::Keyboard {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        scancode: _,
                        key,
                        modifiers: _,
                        raw: _,
                        down: true,
                        repeat: false,
                    } => {
                        println!("Key {} was pressed", key.name());
                    }
                    sdl::Event::Keyboard {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        scancode: _,
                        key,
                        modifiers: _,
                        raw: _,
                        down: false,
                        repeat: _,
                    } => {
                        println!("Key {} was released", key.name());
                    }
                    _ => (),
                }
            }

            self.linear_rendergraph
                .start()
                .with_pass(None, |pass| {
                    pass.bind_graphics_pipeline(&self.graphics_pipeline)
                        .set_scissor(window_width, window_height)
                        .set_viewport(window_width, window_height, 0.0, 1.0)
                        .clear_color_attachment(0, 0.20, 0.15, 0.65, 1.0)
                        .push_constants(&[self.shader_data_buffer.device_address()])
                        .draw(6, 1);
                })
                .end()
                .present();
        }
    }
}
