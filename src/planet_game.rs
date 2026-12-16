use std::{rc::Rc, sync::Arc};

use ash::vk;
use glam::{Mat3, Mat4, Vec2, Vec3, camera};
use shaderc::ShaderKind;

use crate::{
    input::InputState,
    rendering::{
        Context, LinearRendergraph,
        vulkan::{
            Buffer, GraphicsPipeline, Image, ImageDescriptorSet, ImageView, ShaderModule, Swapchain,
        },
    },
    sdl::{self, KeyName, MouseButton},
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
    camera_position: Vec3,
    camera_rotation: Mat3,
    camera_projection: Mat4,
}

impl ShaderData {
    pub fn new() -> Self {
        Self {
            rects: vk::DeviceAddress::default(),
            camera_position: Vec3::default(),
            camera_rotation: Mat3::default(),
            camera_projection: Mat4::default(),
        }
    }
}

struct Camera {
    pub position: Vec3,
    pub rotation: Vec3,
    pub fov: f32,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            position: Vec3::default(),
            rotation: Vec3::default(),
            fov: 60.0,
        }
    }

    pub fn rotation_matrix(&self) -> Mat3 {
        Mat3::default().mul_mat3(&Mat3::from_rotation_z(self.rotation.z))
    }
}

pub struct PlanetGame {
    swapchain: Arc<Swapchain>,
    graphics_context: Arc<Context>,
    linear_rendergraph: LinearRendergraph,
    graphics_pipeline: Arc<GraphicsPipeline>,
    post_process_pipeline: Arc<GraphicsPipeline>,
    window: sdl::Window,
    sdl_context: Rc<sdl::Context>,
    input_state: InputState,
    image: Arc<Image>,
    image_view: Arc<ImageView>,
    shader_data_buffer: Arc<Buffer<ShaderData>>,
    rect_data_buffer: Arc<Buffer<Rect>>,
    image_descriptor_set: Arc<ImageDescriptorSet>,
    camera: Camera,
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
                "vert.glsl".into(),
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
            .with_push_constant_ranges(vec![
                vk::PushConstantRange::default()
                    .stage_flags(vk::ShaderStageFlags::VERTEX)
                    .size(size_of::<vk::DeviceAddress>() as u32),
            ])
            .with_shader_modules(shader_modules.into_iter().collect())
            .with_viewport_count(1)
            .with_scissor_count(1)
            .with_dynamic_states(vec![vk::DynamicState::SCISSOR, vk::DynamicState::VIEWPORT])
            .with_color_attachment_formats(vec![swapchain.image_format()])
            .with_depth_attachment_format(swapchain.depth_format())
            .with_depth_state(true, true, vk::CompareOp::LESS_OR_EQUAL)
            .with_cull_mode(vk::CullModeFlags::NONE)
            .with_line_width(1.0)
            .with_front_face(vk::FrontFace::CLOCKWISE)
            .build()
            .unwrap();

        let shader_modules = [
            ShaderModule::new(
                graphics_context.clone(),
                ShaderKind::Vertex,
                "post_process.vert".into(),
            )
            .unwrap(),
            ShaderModule::new(
                graphics_context.clone(),
                ShaderKind::Fragment,
                "post_process.frag".into(),
            )
            .unwrap(),
        ];

        let (window_width, window_height) = window.pixel_size().unwrap();

        let image = Image::new(
            graphics_context.clone(),
            vk::Format::B8G8R8A8_SRGB,
            window_width as u32,
            window_height as u32,
        )
        .unwrap();

        let image_view = ImageView::new(graphics_context.clone(), &image).unwrap();

        let image_descriptor_set = ImageDescriptorSet::builder(graphics_context.clone())
            .add_image("image", &image)
            .build()
            .unwrap();

        let post_process_pipeline = GraphicsPipeline::builder(graphics_context.clone())
            .with_image_descriptor_sets(vec![&image_descriptor_set])
            .with_push_constant_ranges(vec![
                vk::PushConstantRange::default()
                    .stage_flags(vk::ShaderStageFlags::VERTEX)
                    .size(size_of::<vk::DeviceAddress>() as u32),
            ])
            .with_shader_modules(shader_modules.into_iter().collect())
            .with_viewport_count(1)
            .with_scissor_count(1)
            .with_dynamic_states(vec![vk::DynamicState::SCISSOR, vk::DynamicState::VIEWPORT])
            .with_color_attachment_formats(vec![swapchain.image_format()])
            .with_depth_attachment_format(swapchain.depth_format())
            .with_depth_state(false, false, vk::CompareOp::LESS_OR_EQUAL)
            .with_cull_mode(vk::CullModeFlags::NONE)
            .with_line_width(1.0)
            .with_front_face(vk::FrontFace::CLOCKWISE)
            .build()
            .unwrap();

        let camera = Camera::new();

        let rects = [Rect::new(0.0, 0.0, 1.0, 1.0)];

        let rect_data_buffer = Buffer::from_slice(graphics_context.clone(), &rects).unwrap();

        let shader_data_buffer = Buffer::sized(graphics_context.clone(), 1).unwrap();

        window.set_visible(true).unwrap();

        Self {
            input_state: InputState::new(),
            sdl_context,
            window,
            graphics_context,
            swapchain,
            linear_rendergraph,
            graphics_pipeline,
            post_process_pipeline,
            shader_data_buffer,
            rect_data_buffer,
            camera,
            image,
            image_view,
            image_descriptor_set,
        }
    }

    pub fn run(&mut self) {
        let mut running = true;
        while running {
            let (window_width, window_height) = self.window.pixel_size().unwrap();
            let (window_width, window_height) = (window_width as f32, window_height as f32);

            self.input_state.poll();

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
                        down,
                        repeat: false,
                    } => {
                        self.input_state.update_key_state(key, down);
                    }
                    sdl::Event::MouseButton {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        button,
                        down,
                        clicks: _,
                        x: _,
                        y: _,
                    } => {
                        self.input_state
                            .update_mouse_button_state(button.into(), down);
                    }
                    sdl::Event::MouseMotion {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        state: _,
                        x,
                        y,
                        xrel,
                        yrel,
                    } => {
                        self.input_state
                            .update_mouse_motion(Vec2::new(x, y), Vec2::new(xrel, yrel));
                    }
                    sdl::Event::MouseWheel {
                        event_type: _,
                        timestamp: _,
                        window_id: _,
                        which: _,
                        x,
                        y,
                        direction: _,
                        mouse_x: _,
                        mouse_y: _,
                        integer_x: _,
                        integer_y: _,
                    } => {
                        self.input_state.update_mouse_scroll(Vec2::new(x, y));
                    }
                    _ => (),
                }
            }

            let data = [ShaderData {
                rects: self.rect_data_buffer.device_address(),
                camera_position: self.camera.position,
                camera_rotation: Mat3::from_euler(
                    glam::EulerRot::XYZ,
                    0.0,
                    0.0,
                    self.camera.rotation.z.to_radians(),
                ),
                camera_projection: camera::rh::proj::vulkan::perspective(
                    self.camera.fov.to_radians(),
                    window_width / window_height,
                    0.1,
                    1000.0,
                ),
            }];

            self.camera.rotation.z += 1.0;

            self.shader_data_buffer.update(0, &data);

            self.linear_rendergraph
                .start()
                .with_pass(Some(vec![(&self.image, &self.image_view)]), |pass| {
                    pass.bind_graphics_pipeline(&self.graphics_pipeline)
                        .set_scissor(window_width, window_height)
                        .set_viewport(window_width, window_height, 0.0, 1.0)
                        .clear_color_attachment(0, 0.20, 0.15, 0.65, 1.0)
                        .clear_depth_attachment()
                        .push_constants(&[self.shader_data_buffer.device_address()])
                        .draw(6, 1);
                })
                .with_pass(None, |pass| {
                    pass.bind_graphics_pipeline(&self.post_process_pipeline)
                        .set_scissor(window_width, window_height)
                        .set_viewport(window_width, window_height, 0.0, 1.0)
                        .bind_image_descriptor_set(&self.image_descriptor_set)
                        .draw(3, 1);
                })
                .end()
                .present();
        }
    }
}
