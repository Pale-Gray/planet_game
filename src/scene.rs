use std::{cell::RefCell, rc::Rc};

use ash::vk;
use glam::{Mat4, Vec2, Vec3};

use crate::{
    input::InputState,
    rendering::{
        self, LinearRendergraph,
        vulkan::{Buffer, GraphicsPipeline, ShaderModule, Swapchain},
    },
    sdl,
};

pub struct FrameState {
    graphics_context: Rc<rendering::Context>,
    swapchain: Rc<Swapchain>,
    sdl_context: Rc<sdl::Context>,
    window: Rc<sdl::Window>,
    input_state: Rc<RefCell<InputState>>,
    delta_time: f64,
    tick_delta_time: f64,
}

pub trait Scene {
    fn new(
        graphics_context: Rc<rendering::Context>,
        swapchain: Rc<Swapchain>,
        sdl_context: Rc<sdl::Context>,
        input_state: Rc<RefCell<InputState>>,
        window: Rc<sdl::Window>,
    ) -> Self
    where
        Self: Sized;

    fn tick_update(&mut self, frame_state: FrameState);

    fn update(&mut self, frame_state: FrameState);
}

pub struct SceneState {
    graphics_context: Rc<rendering::Context>,
    sdl_context: Rc<sdl::Context>,
    swapchain: Rc<Swapchain>,
    input_state: Rc<RefCell<InputState>>,
    window: Rc<sdl::Window>,
    current_scene: Option<Box<dyn Scene>>,
}

impl SceneState {
    pub fn new(
        graphics_context: Rc<rendering::Context>,
        sdl_context: Rc<sdl::Context>,
        swapchain: Rc<Swapchain>,
        input_state: Rc<RefCell<InputState>>,
        window: Rc<sdl::Window>,
    ) -> Self {
        Self {
            graphics_context,
            sdl_context,
            swapchain,
            input_state,
            window,
            current_scene: None,
        }
    }

    pub fn change_scene<S: Scene + 'static>(&mut self) {
        self.current_scene = Some(Box::new(S::new(
            self.graphics_context.clone(),
            self.swapchain.clone(),
            self.sdl_context.clone(),
            self.input_state.clone(),
            self.window.clone(),
        )));
    }

    pub fn tick_update(&mut self, delta_time: f64, tick_delta_time: f64) {
        if let Some(scene) = self.current_scene.as_mut() {
            let frame_state = FrameState {
                graphics_context: self.graphics_context.clone(),
                sdl_context: self.sdl_context.clone(),
                swapchain: self.swapchain.clone(),
                input_state: self.input_state.clone(),
                window: self.window.clone(),
                delta_time,
                tick_delta_time,
            };

            scene.tick_update(frame_state);
        }
    }

    pub fn update(&mut self, delta_time: f64, tick_delta_time: f64) {
        if let Some(scene) = self.current_scene.as_mut() {
            let frame_state = FrameState {
                graphics_context: self.graphics_context.clone(),
                sdl_context: self.sdl_context.clone(),
                swapchain: self.swapchain.clone(),
                input_state: self.input_state.clone(),
                window: self.window.clone(),
                delta_time,
                tick_delta_time,
            };

            scene.update(frame_state);
        }
    }
}

struct Camera {
    position: Vec3,
    rotation: Vec3,
    fov: f32,
}

#[repr(C, packed)]
struct Rect {
    position: Vec3,
    tangent: Vec3,
    bitangent: Vec3,
    size: Vec2,
}

impl Rect {
    fn new(position: Vec3, tangent: Vec3, bitangent: Vec3, size: Vec2) -> Self {
        Self {
            position,
            tangent,
            bitangent,
            size,
        }
    }
}

#[repr(C, packed)]
struct ShaderData {
    rects: vk::DeviceAddress,
    camera_position: Mat4,
    camera_rotation: Mat4,
    camera_projection: Mat4,
}

pub struct MainScene {
    rendergraph: LinearRendergraph,
    camera: Camera,
    rect_buffer: Rc<Buffer<Rect>>,
    shader_data_buffer: Rc<Buffer<ShaderData>>,
    graphics_pipeline: Rc<GraphicsPipeline>,
}

impl Scene for MainScene {
    fn new(
        graphics_context: Rc<rendering::Context>,
        swapchain: Rc<Swapchain>,
        _: Rc<sdl::Context>,
        _: Rc<RefCell<InputState>>,
        window: Rc<sdl::Window>,
    ) -> Self
    where
        Self: Sized,
    {
        window.set_relative_mouse_mode(true).unwrap();

        let rect_buffer = Buffer::from_slice(
            graphics_context.clone(),
            &[Rect::new(
                Vec3::new(0.0, 5.0, 0.0),
                Vec3::Z,
                Vec3::X,
                Vec2::ONE,
            )],
        )
        .unwrap();
        let shader_data_buffer = Buffer::sized(graphics_context.clone(), 1).unwrap();

        let graphics_pipeline = GraphicsPipeline::builder(graphics_context.clone())
            .with_push_constant_ranges(vec![
                vk::PushConstantRange::default()
                    .stage_flags(vk::ShaderStageFlags::VERTEX)
                    .size(size_of::<vk::DeviceAddress>() as u32),
            ])
            .with_scissor_count(1)
            .with_viewport_count(1)
            .with_cull_mode(vk::CullModeFlags::BACK)
            .with_line_width(1.0)
            .with_dynamic_states(vec![vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR])
            .with_front_face(vk::FrontFace::CLOCKWISE)
            .with_depth_state(true, true, vk::CompareOp::LESS_OR_EQUAL)
            .with_shader_modules(vec![
                ShaderModule::new(
                    graphics_context.clone(),
                    shaderc::ShaderKind::Vertex,
                    "vert.glsl".into(),
                )
                .unwrap(),
                ShaderModule::new(
                    graphics_context.clone(),
                    shaderc::ShaderKind::Fragment,
                    "frag.glsl".into(),
                )
                .unwrap(),
            ])
            .with_depth_attachment_format(swapchain.depth_format())
            .with_color_attachment_formats(vec![swapchain.image_format()])
            .build()
            .unwrap();

        Self {
            rendergraph: LinearRendergraph::new(graphics_context.clone(), swapchain.clone()),
            camera: Camera {
                position: Vec3::ZERO,
                rotation: Vec3::ZERO,
                fov: 60.0,
            },
            rect_buffer,
            shader_data_buffer,
            graphics_pipeline,
        }
    }

    fn tick_update(&mut self, _: FrameState) {}

    fn update(&mut self, frame_state: FrameState) {
        println!("deltatime: {:.}", frame_state.delta_time);

        let (window_width, window_height) = frame_state.window.pixel_size().unwrap();
        let (window_width, window_height) = (window_width as f32, window_height as f32);

        let input_state = frame_state.input_state.borrow();

        if frame_state.window.relative_mouse_mode_enabled() {
            self.camera.rotation.z += -input_state.mouse_delta().x;
            self.camera.rotation.x += input_state.mouse_delta().y;
        }

        if input_state.key_pressed(sdl::Keycode::ESCAPE) {
            frame_state
                .window
                .set_relative_mouse_mode(!frame_state.window.relative_mouse_mode_enabled())
                .unwrap();
        }

        if input_state.key_down(sdl::Keycode::W) {
            self.camera.position.y += 0.05 * self.camera.rotation.z.to_radians().cos();
            self.camera.position.x -= 0.05 * self.camera.rotation.z.to_radians().sin();
        }

        if input_state.key_down(sdl::Keycode::A) {
            self.camera.position.y -= 0.05 * self.camera.rotation.z.to_radians().sin();
            self.camera.position.x -= 0.05 * self.camera.rotation.z.to_radians().cos();
        }

        if input_state.key_down(sdl::Keycode::S) {
            self.camera.position.y -= 0.05 * self.camera.rotation.z.to_radians().cos();
            self.camera.position.x += 0.05 * self.camera.rotation.z.to_radians().sin();
        }

        if input_state.key_down(sdl::Keycode::D) {
            self.camera.position.y += 0.05 * self.camera.rotation.z.to_radians().sin();
            self.camera.position.x += 0.05 * self.camera.rotation.z.to_radians().cos();
        }

        self.shader_data_buffer.update(
            0,
            &[ShaderData {
                rects: self.rect_buffer.device_address(),
                camera_position: Mat4::from_translation(self.camera.position).inverse(),
                camera_rotation: Mat4::from_rotation_x(self.camera.rotation.x.to_radians())
                    * Mat4::from_rotation_z(self.camera.rotation.z.to_radians()).inverse(),
                camera_projection: glam::camera::lh::proj::vulkan::perspective(
                    self.camera.fov.to_radians(),
                    window_width / window_height,
                    0.1,
                    100.0,
                ),
            }],
        );

        self.rendergraph
            .start()
            .with_pass(None, |pass| {
                pass.bind_graphics_pipeline(&self.graphics_pipeline)
                    .set_viewport(window_width, window_height, 0.0, 1.0)
                    .set_scissor(window_width, window_height)
                    .clear_depth_attachment()
                    .clear_color_attachment(0, 0.15, 0.15, 0.5, 1.0)
                    .push_constants(&[self.shader_data_buffer.device_address()])
                    .draw(6 * self.rect_buffer.element_count() as u32, 1);
            })
            .end()
            .present();
    }
}
