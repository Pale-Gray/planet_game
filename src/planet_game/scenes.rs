use std::{collections::HashMap, fmt::Display};

use ash::vk;
use glam::{IVec3, Mat3, Mat4, Vec3, camera};

use crate::{
    rendering::vulkan::{Buffer, GraphicsPipeline, ShaderModule},
    scene::{Scene, SceneCreationState, SceneRenderState, SceneTickUpdateState, SceneUpdateState},
    sdl,
};

const CHUNK_SIZE: usize = 16;
const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

#[derive(Clone, Copy)]
struct LocalPosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Display for LocalPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl From<GlobalPosition> for LocalPosition {
    fn from(value: GlobalPosition) -> Self {
        Self {
            x: value.x & (CHUNK_SIZE - 1) as i32,
            y: value.y & (CHUNK_SIZE - 1) as i32,
            z: value.z & (CHUNK_SIZE - 1) as i32,
        }
    }
}

impl From<IVec3> for LocalPosition {
    fn from(value: IVec3) -> Self {
        Self {
            x: value.x & (CHUNK_SIZE - 1) as i32,
            y: value.y & (CHUNK_SIZE - 1) as i32,
            z: value.z & (CHUNK_SIZE - 1) as i32,
        }
    }
}

impl LocalPosition {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self {
            x: x & (CHUNK_SIZE - 1) as i32,
            y: y & (CHUNK_SIZE - 1) as i32,
            z: z & (CHUNK_SIZE - 1) as i32,
        }
    }
}

#[derive(Clone, Copy)]
struct GlobalPosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Display for GlobalPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl From<IVec3> for GlobalPosition {
    fn from(value: IVec3) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
        }
    }
}

impl From<ChunkPosition> for GlobalPosition {
    fn from(value: ChunkPosition) -> Self {
        Self {
            x: value.x * CHUNK_SIZE as i32,
            y: value.y * CHUNK_SIZE as i32,
            z: value.z * CHUNK_SIZE as i32,
        }
    }
}

impl GlobalPosition {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
struct ChunkPosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl From<IVec3> for ChunkPosition {
    fn from(value: IVec3) -> Self {
        Self {
            x: value.x / CHUNK_SIZE as i32,
            y: value.y / CHUNK_SIZE as i32,
            z: value.z / CHUNK_SIZE as i32,
        }
    }
}

impl From<GlobalPosition> for ChunkPosition {
    fn from(value: GlobalPosition) -> Self {
        Self {
            x: value.x / CHUNK_SIZE as i32,
            y: value.y / CHUNK_SIZE as i32,
            z: value.z / CHUNK_SIZE as i32,
        }
    }
}

impl ChunkPosition {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

impl From<GlobalPosition> for IVec3 {
    fn from(value: GlobalPosition) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
        }
    }
}

impl From<LocalPosition> for IVec3 {
    fn from(value: LocalPosition) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
        }
    }
}

impl From<ChunkPosition> for IVec3 {
    fn from(value: ChunkPosition) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
        }
    }
}

struct Chunk {
    data: [u8; CHUNK_VOLUME],
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            data: [0; CHUNK_VOLUME],
        }
    }

    pub fn set_data(&mut self, position: LocalPosition, value: u8) {
        let index = (position.x + (position.z * CHUNK_SIZE as i32)) as usize;

        self.data[index] = value;
    }

    pub fn get_data(&self, position: LocalPosition) -> u8 {
        let index = (position.x + (position.z * CHUNK_SIZE as i32)) as usize;

        self.data[index]
    }
}

#[derive(Clone, Copy)]
#[repr(C, packed)]
struct Quad {
    position: Vec3,
    tangent: Vec3,
    bitangent: Vec3,
}

impl Quad {
    pub fn new(position: Vec3, tangent: Vec3, bitangent: Vec3) -> Self {
        Self {
            position,
            tangent,
            bitangent,
        }
    }
}

struct World {
    chunks: HashMap<ChunkPosition, Chunk>,
}

impl World {
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
        }
    }

    pub fn block_at(&self, position: GlobalPosition) -> u8 {
        if let Some(chunk) = self.chunks.get(&position.into()) {
            chunk.get_data(position.into())
        } else {
            0
        }
    }

    pub fn chunk_at(&mut self, position: ChunkPosition) -> Option<&mut Chunk> {
        self.chunks.get_mut(&position)
    }

    pub fn request_chunk(&mut self, position: ChunkPosition) -> &mut Chunk {
        if let Some(chunk) = self.chunks.get_mut(&position) {
            chunk
        } else {
            let chunk = Chunk::new();

            self.chunks.insert(position.clone(), chunk);
            self.chunks.get_mut(&position).unwrap()
        }
    }
}

struct Camera {
    position: Vec3,
    rotation: Vec3,
    fov: f32,
}

#[repr(C, packed)]
struct ShaderData {
    quads: vk::DeviceAddress,
    camera_position: Mat4,
    camera_rotation: Mat4,
    camera_projection: Mat4,
}

pub struct MainScene {
    world: World,
    chunk_quads: Vec<Buffer<Quad>>,
    shader_data: Buffer<ShaderData>,
    graphics_pipeline: GraphicsPipeline,
    camera: Camera,
    time: f64,
}

impl Scene for MainScene {
    fn new(state: SceneCreationState) -> Self
    where
        Self: Sized,
    {
        let chunk_pos = ChunkPosition::new(-14, 60, 40);
        println!(
            "chunk pos to global pos: {}",
            std::convert::Into::<GlobalPosition>::into(chunk_pos)
        );
        let mut world = World::new();
        generate_sphere_world(&mut world, 32);

        let mut chunk_quads = Vec::new();

        for chunk_position in world.chunks.keys().copied().collect::<Vec<ChunkPosition>>() {
            let quads = emit_quads_from_chunk(&mut world, chunk_position);

            chunk_quads.push(Buffer::from_slice(state.context.clone(), &quads).unwrap());
        }

        let shader_data = Buffer::sized(state.context.clone(), 1).unwrap();

        let graphics_pipeline = GraphicsPipeline::builder(state.context.clone())
            .with_push_constant_ranges(vec![
                vk::PushConstantRange::default()
                    .stage_flags(vk::ShaderStageFlags::VERTEX)
                    .size(size_of::<vk::DeviceSize>() as u32),
            ])
            .with_line_width(1.0)
            .with_scissor_count(1)
            .with_viewport_count(1)
            .with_dynamic_states(vec![vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR])
            .with_shader_modules(vec![
                ShaderModule::new(
                    state.context.clone(),
                    shaderc::ShaderKind::Vertex,
                    "vert.glsl".into(),
                )
                .unwrap(),
                ShaderModule::new(
                    state.context.clone(),
                    shaderc::ShaderKind::Fragment,
                    "frag.glsl".into(),
                )
                .unwrap(),
            ])
            .with_cull_mode(vk::CullModeFlags::BACK)
            .with_front_face(vk::FrontFace::CLOCKWISE)
            .with_depth_state(true, true, vk::CompareOp::LESS_OR_EQUAL)
            .with_depth_attachment_format(state.swapchain.depth_format())
            .with_color_attachment_formats(vec![state.swapchain.image_format()])
            .build()
            .unwrap();

        Self {
            world,
            chunk_quads,
            shader_data,
            graphics_pipeline,
            camera: Camera {
                position: Vec3::ZERO,
                rotation: Vec3::ZERO,
                fov: 60.0,
            },
            time: 0.0,
        }
    }

    fn tick_update(&mut self, _: SceneTickUpdateState) {}

    fn update(&mut self, state: SceneUpdateState) {
        if state.input_state.key_pressed(sdl::Keycode::ESCAPE) {
            state
                .window
                .set_relative_mouse_mode(!state.window.relative_mouse_mode_enabled())
                .unwrap();
        }

        let camera_speed = 5.0;

        if state.window.relative_mouse_mode_enabled() {
            let mouse_delta = state.input_state.mouse_delta();

            self.camera.rotation.z += mouse_delta.x;
            self.camera.rotation.x += mouse_delta.y;

            if state.input_state.key_down(sdl::Keycode::W) {
                self.camera.position.y += (self.camera.rotation.z.to_radians().cos()
                    * camera_speed)
                    * state.delta_time as f32;

                self.camera.position.x += (self.camera.rotation.z.to_radians().sin()
                    * camera_speed)
                    * state.delta_time as f32;
            }

            if state.input_state.key_down(sdl::Keycode::SPACE) {
                self.camera.position.y += camera_speed * state.delta_time as f32;
            }

            if state.input_state.key_down(sdl::Keycode::LSHIFT) {
                self.camera.position.y -= camera_speed * state.delta_time as f32;
            }
        }

        self.time += state.delta_time;
    }

    fn render_frame(&mut self, state: SceneRenderState) {
        state.rendergraph.with_pass(
            vec![state.swapchain_image],
            state.swapchain_depth_image,
            |pass| {
                pass.set_scissor(state.window_size.0 as f32, state.window_size.1 as f32)
                    .set_viewport(
                        state.window_size.0 as f32,
                        state.window_size.1 as f32,
                        0.0,
                        1.0,
                    )
                    .clear_color_attachment(0, 0.2, 0.1, 0.8, 1.0)
                    .bind_graphics_pipeline(&self.graphics_pipeline);

                for quad_buffer in &self.chunk_quads {
                    self.shader_data.update(
                        0,
                        std::slice::from_ref(&ShaderData {
                            quads: quad_buffer.device_address(),
                            camera_position: Mat4::from_translation(self.camera.position).inverse(),
                            camera_rotation: Mat4::from_rotation_y(
                                self.camera.rotation.y.to_radians(),
                            )
                            .inverse(),
                            camera_projection: camera::lh::proj::vulkan::perspective(
                                self.camera.fov.to_radians(),
                                state.window_size.0 as f32 / state.window_size.1 as f32,
                                0.1,
                                100.0,
                            ),
                        }),
                    );

                    pass.push_constants(
                        &self.graphics_pipeline,
                        std::slice::from_ref(&self.shader_data.device_address()),
                    );
                    pass.draw(6, 1);
                }
            },
        );
    }
}

fn generate_sphere_world(world: &mut World, sphere_radius: i32) {
    for x in -sphere_radius..=sphere_radius {
        for y in -sphere_radius..=sphere_radius {
            for z in -sphere_radius..=sphere_radius {
                let position = GlobalPosition::new(x, y, z);
                let center = IVec3::ZERO;

                let chunk = world.request_chunk(position.into());

                if center.distance_squared(position.into()) <= sphere_radius {
                    chunk.set_data(position.into(), 1);
                }
            }
        }
    }
}

fn emit_quads_from_chunk(world: &mut World, chunk_position: ChunkPosition) -> Vec<Quad> {
    let mut quads = Vec::new();

    for x in 0..CHUNK_SIZE as i32 {
        for y in 0..CHUNK_SIZE as i32 {
            for z in 0..CHUNK_SIZE as i32 {
                let world_position: GlobalPosition =
                    (IVec3::new(x, y, z) + IVec3::from(chunk_position)).into();

                if world
                    .request_chunk(world_position.into())
                    .get_data(world_position.into())
                    != 0
                {
                    if world
                        .request_chunk((IVec3::from(world_position) + IVec3::Z).into())
                        .get_data((IVec3::from(world_position) + IVec3::Z).into())
                        == 0
                    {
                        quads.push(Quad::new(
                            (IVec3::from(world_position) + IVec3::Z).as_vec3(),
                            Vec3::Y,
                            Vec3::X,
                        ));
                    }
                }
            }
        }
    }

    quads
}
