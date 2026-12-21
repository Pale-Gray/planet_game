use std::{cell::RefCell, rc::Rc};

use ash::vk;
use glam::{Mat4, Vec2, Vec3};

use crate::{
    input::InputState,
    rendering::{
        self, LinearRendergraph, TaggedTextureAtlas,
        vulkan::{Buffer, GraphicsPipeline, Image, ShaderModule, Swapchain},
    },
    sdl,
};

pub struct FrameState {
    pub graphics_context: Rc<rendering::Context>,
    pub swapchain: Rc<RefCell<Swapchain>>,
    pub sdl_context: Rc<sdl::Context>,
    pub window: Rc<sdl::Window>,
    pub input_state: Rc<RefCell<InputState>>,
    pub rendergraph: Rc<RefCell<LinearRendergraph>>,
    pub delta_time: f64,
    pub tick_delta_time: f64,
}

pub trait Scene {
    fn new(
        graphics_context: Rc<rendering::Context>,
        swapchain: Rc<RefCell<Swapchain>>,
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
    swapchain: Rc<RefCell<Swapchain>>,
    input_state: Rc<RefCell<InputState>>,
    window: Rc<sdl::Window>,
    rendergraph: Rc<RefCell<LinearRendergraph>>,
    current_scene: Option<Box<dyn Scene>>,
}

impl SceneState {
    pub fn new(
        graphics_context: Rc<rendering::Context>,
        sdl_context: Rc<sdl::Context>,
        swapchain: Rc<RefCell<Swapchain>>,
        input_state: Rc<RefCell<InputState>>,
        window: Rc<sdl::Window>,
    ) -> Self {
        Self {
            rendergraph: Rc::new(RefCell::new(LinearRendergraph::new(
                graphics_context.clone(),
                swapchain.clone(),
            ))),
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
                rendergraph: self.rendergraph.clone(),
                delta_time,
                tick_delta_time,
            };

            scene.tick_update(frame_state);
        }
    }

    pub fn recreate_rendergraph(&mut self) {
        self.rendergraph = Rc::new(RefCell::new(LinearRendergraph::new(
            self.graphics_context.clone(),
            self.swapchain.clone(),
        )));
    }

    pub fn should_render_frame(&mut self) -> bool {
        if self
            .rendergraph
            .borrow_mut()
            .try_acquire_next_swapchain_image()
            .is_err()
        {
            self.rendergraph = Rc::new(RefCell::new(LinearRendergraph::new(
                self.graphics_context.clone(),
                self.swapchain.clone(),
            )));

            return false;
        }

        true
    }

    pub fn update(&mut self, delta_time: f64, tick_delta_time: f64) {
        if let Some(scene) = self.current_scene.as_mut() {
            let frame_state = FrameState {
                graphics_context: self.graphics_context.clone(),
                sdl_context: self.sdl_context.clone(),
                swapchain: self.swapchain.clone(),
                input_state: self.input_state.clone(),
                window: self.window.clone(),
                rendergraph: self.rendergraph.clone(),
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
    camera: Camera,
    rect_buffer: Rc<Buffer<Rect>>,
    shader_data_buffer: Rc<Buffer<ShaderData>>,
    graphics_pipeline: Rc<GraphicsPipeline>,
    test_image: Rc<Image>,
}

impl Scene for MainScene {
    fn new(
        graphics_context: Rc<rendering::Context>,
        swapchain: Rc<RefCell<Swapchain>>,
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

        let test_image = Image::from_file(
            graphics_context.clone(),
            vk::Format::R8G8B8A8_SRGB,
            "sprite.png".into(),
        )
        .unwrap();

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
            .with_depth_attachment_format(swapchain.borrow().depth_format())
            .with_color_attachment_formats(vec![swapchain.borrow().image_format()])
            .build()
            .unwrap();

        let test_atlas =
            TaggedTextureAtlas::from_file(graphics_context.clone(), "test.toml".into()).unwrap();

        Self {
            camera: Camera {
                position: Vec3::ZERO,
                rotation: Vec3::ZERO,
                fov: 60.0,
            },
            rect_buffer,
            shader_data_buffer,
            graphics_pipeline,
            test_image,
        }
    }

    fn tick_update(&mut self, _: FrameState) {}

    fn update(&mut self, frame_state: FrameState) {
        let (window_width, window_height) = frame_state.window.pixel_size().unwrap();
        let (window_width, window_height) = (window_width as f32, window_height as f32);

        let movement_speed = 5.0;
        let mouse_rotation_angle = 1.0;

        let input_state = frame_state.input_state.borrow();

        if frame_state.window.relative_mouse_mode_enabled() {
            self.camera.rotation.z += -input_state.mouse_delta().x * mouse_rotation_angle;
            self.camera.rotation.x += input_state.mouse_delta().y * mouse_rotation_angle;
        }

        if input_state.key_pressed(sdl::Keycode::ESCAPE) {
            frame_state
                .window
                .set_relative_mouse_mode(!frame_state.window.relative_mouse_mode_enabled())
                .unwrap();
        }

        if input_state.key_down(sdl::Keycode::W) {
            self.camera.position.y += (movement_speed * self.camera.rotation.z.to_radians().cos())
                * frame_state.delta_time as f32;
            self.camera.position.x -= (movement_speed * self.camera.rotation.z.to_radians().sin())
                * frame_state.delta_time as f32;
        }

        if input_state.key_down(sdl::Keycode::A) {
            self.camera.position.y -= (movement_speed * self.camera.rotation.z.to_radians().sin())
                * frame_state.delta_time as f32;
            self.camera.position.x -= (movement_speed * self.camera.rotation.z.to_radians().cos())
                * frame_state.delta_time as f32;
        }

        if input_state.key_down(sdl::Keycode::S) {
            self.camera.position.y -= (movement_speed * self.camera.rotation.z.to_radians().cos())
                * frame_state.delta_time as f32;
            self.camera.position.x += (movement_speed * self.camera.rotation.z.to_radians().sin())
                * frame_state.delta_time as f32;
        }

        if input_state.key_down(sdl::Keycode::D) {
            self.camera.position.y += (movement_speed * self.camera.rotation.z.to_radians().sin())
                * frame_state.delta_time as f32;
            self.camera.position.x += (movement_speed * self.camera.rotation.z.to_radians().cos())
                * frame_state.delta_time as f32;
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

        frame_state
            .rendergraph
            .borrow_mut()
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
