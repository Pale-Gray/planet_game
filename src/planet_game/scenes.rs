use std::{
    collections::HashMap,
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
};

use ash::vk;
use color::ColorSpace;
use glam::{Mat4, Vec3, camera};

use crate::{
    planet_game::{
        core::{Block, BlockImplementation, Cube, Face, Quad, World},
        positioning::{ChunkPosition, GlobalPosition, LocalPosition},
    },
    rendering::{
        AtlasTags, CombinedImageSamplerDescriptorSet,
        vulkan::{Buffer, GraphicsPipeline, Image, ShaderModule},
    },
    scene::{Scene, SceneCreationState, SceneRenderState, SceneTickUpdateState, SceneUpdateState},
    sdl,
};

struct Camera {
    position: Vec3,
    rotation: Vec3,
    fov: f32,
}

#[repr(C, packed)]
struct ShaderData {
    quads: vk::DeviceAddress,
    chunk_position: Vec3,
    camera_position: Mat4,
    camera_rotation: Mat4,
    camera_projection: Mat4,
}

struct ChunkData {
    position: ChunkPosition,
    quad_buffer: Buffer<Quad>,
    data_buffer: Buffer<ShaderData>,
}

pub struct MainScene {
    world: World,
    chunk_data: Vec<ChunkData>,
    graphics_pipeline: GraphicsPipeline,
    combined_image_sampler_descriptor_set: CombinedImageSamplerDescriptorSet,
    camera: Camera,
    time: f64,
}

impl Scene for MainScene {
    fn new(state: SceneCreationState) -> Self
    where
        Self: Sized,
    {
        let mut world = World::new();
        generate_sphere_world(&mut world, 32);

        let mut chunk_data = Vec::new();

        let atlas_image = Image::from_file(
            state.context.clone(),
            vk::Format::R8G8B8A8_SRGB,
            "atlas.png".into(),
        )
        .unwrap();

        let atlas_tags = AtlasTags::new("atlas.toml".into());

        for chunk_position in world
            .chunks()
            .keys()
            .copied()
            .collect::<Vec<ChunkPosition>>()
        {
            let quads = emit_quads_from_chunk(&mut world, chunk_position, &atlas_tags);

            if !quads.is_empty() {
                chunk_data.push(ChunkData {
                    position: chunk_position,
                    quad_buffer: Buffer::from_slice(state.context.clone(), &quads).unwrap(),
                    data_buffer: Buffer::sized(state.context.clone(), 1).unwrap(),
                });
            }
        }

        let mut combined_image_sampler_descriptor_set =
            CombinedImageSamplerDescriptorSet::new(state.context.clone());

        combined_image_sampler_descriptor_set.add_image(
            "atlas",
            Image::from_file(
                state.context.clone(),
                vk::Format::R8G8B8A8_SRGB,
                "atlas.png".into(),
            )
            .unwrap(),
        );

        let graphics_pipeline = GraphicsPipeline::builder(state.context.clone())
            .with_push_constant_ranges(vec![
                vk::PushConstantRange::default()
                    .stage_flags(vk::ShaderStageFlags::VERTEX)
                    .size(size_of::<vk::DeviceSize>() as u32),
            ])
            .with_combined_image_sampler_descriptor_sets(vec![
                &combined_image_sampler_descriptor_set,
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
            chunk_data,
            graphics_pipeline,
            combined_image_sampler_descriptor_set,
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

            self.camera.rotation.z -= mouse_delta.x * 0.25;
            self.camera.rotation.x -= mouse_delta.y * 0.25;

            if state.input_state.key_down(sdl::Keycode::W) {
                self.camera.position.y += (self.camera.rotation.z.to_radians().cos()
                    * camera_speed)
                    * state.delta_time as f32;

                self.camera.position.x -= (self.camera.rotation.z.to_radians().sin()
                    * camera_speed)
                    * state.delta_time as f32;
            }

            if state.input_state.key_down(sdl::Keycode::S) {
                self.camera.position.y -= (self.camera.rotation.z.to_radians().cos()
                    * camera_speed)
                    * state.delta_time as f32;

                self.camera.position.x += (self.camera.rotation.z.to_radians().sin()
                    * camera_speed)
                    * state.delta_time as f32;
            }

            if state.input_state.key_down(sdl::Keycode::A) {
                self.camera.position.y -= (self.camera.rotation.z.to_radians().sin()
                    * camera_speed)
                    * state.delta_time as f32;

                self.camera.position.x -= (self.camera.rotation.z.to_radians().cos()
                    * camera_speed)
                    * state.delta_time as f32;
            }

            if state.input_state.key_down(sdl::Keycode::D) {
                self.camera.position.y += (self.camera.rotation.z.to_radians().sin()
                    * camera_speed)
                    * state.delta_time as f32;

                self.camera.position.x += (self.camera.rotation.z.to_radians().cos()
                    * camera_speed)
                    * state.delta_time as f32;
            }

            if state.input_state.key_down(sdl::Keycode::SPACE) {
                self.camera.position.z += camera_speed * state.delta_time as f32;
            }

            if state.input_state.key_down(sdl::Keycode::LSHIFT) {
                self.camera.position.z -= camera_speed * state.delta_time as f32;
            }
        }

        self.time += state.delta_time;
    }

    fn render_frame(&mut self, state: SceneRenderState) {
        let color = color::Hsl::to_linear_srgb([self.time as f32 * 90.0, 25.0, 25.0]);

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
                    .clear_color_attachment(0, color[0], color[1], color[2], 1.0)
                    .clear_depth_attachment()
                    .bind_graphics_pipeline(&self.graphics_pipeline)
                    .bind_combined_image_sampler_descriptor_set(
                        &self.combined_image_sampler_descriptor_set,
                        &self.graphics_pipeline,
                    );

                for data in &self.chunk_data {
                    pass.update_buffer(
                        &data.data_buffer,
                        0,
                        std::slice::from_ref(&ShaderData {
                            quads: data.quad_buffer.device_address(),
                            chunk_position: data.position.into(),
                            camera_position: Mat4::from_translation(self.camera.position).inverse(),
                            camera_rotation: (Mat4::from_rotation_z(
                                self.camera.rotation.z.to_radians(),
                            ) * Mat4::from_rotation_x(
                                self.camera.rotation.x.to_radians(),
                            ))
                            .inverse(),
                            camera_projection: camera::lh::proj::vulkan::perspective(
                                self.camera.fov.to_radians(),
                                state.window_size.0 as f32 / state.window_size.1 as f32,
                                0.1,
                                100.0,
                            ),
                        }),
                    )
                    .push_constants(
                        &self.graphics_pipeline,
                        std::slice::from_ref(&data.data_buffer.device_address()),
                    )
                    .draw(6 * data.quad_buffer.element_count() as u32, 1);
                }
            },
        );
    }
}

const CHUNK_SIZE: i32 = 16;

struct Thing;

impl BlockImplementation for Thing {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self
    }

    fn get_model_cubes(&self, cube_vec: &mut Vec<Cube>) {
        cube_vec.push(
            Cube::builder()
                .with_start(Vec3::ONE / 2.0)
                .with_end(Vec3::ONE)
                .with_texture(Face::Top, "random_thing")
                .build(),
        );
    }
}

fn generate_sphere_world(world: &mut World, sphere_radius: i32) {
    let block = Block::new::<Thing>("solid");

    for x in -sphere_radius..sphere_radius {
        for y in -sphere_radius..sphere_radius {
            for z in -sphere_radius..sphere_radius {
                let position = GlobalPosition::new(x, y, z);
                let center = Vec3::ZERO;

                let chunk = world.request_chunk(position.into());

                if center.distance(position.into()).floor() <= sphere_radius as f32 {
                    chunk.set_block(position.into(), Some(&block));
                }
            }
        }
    }
}

fn emit_quads_from_chunk(
    world: &mut World,
    chunk_position: ChunkPosition,
    atlas: &AtlasTags,
) -> Vec<Quad> {
    let mut quads = Vec::new();

    for x in 0..CHUNK_SIZE {
        for y in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                let world_position: GlobalPosition = GlobalPosition::new(x, y, z)
                    + GlobalPosition::new(
                        chunk_position.x * CHUNK_SIZE,
                        chunk_position.y * CHUNK_SIZE,
                        chunk_position.z * CHUNK_SIZE,
                    );

                if world.block_at(world_position).is_some() {
                    if world.block_at(world_position + GlobalPosition::Z).is_none() {
                        let block = Block::new::<Thing>("solid");
                        let mut cube_vec = Vec::new();

                        block.get_model_cubes(&mut cube_vec);

                        for cube in cube_vec {
                            let mut q = Vec::new();

                            cube.get_quads(atlas, &mut q);
                            for qd in q.iter_mut() {
                                qd.moved_to(world_position.into());
                            }

                            quads.extend_from_slice(&q);
                        }
                        // quads.push(Quad::new(
                        //     (world_position + GlobalPosition::Z).into(),
                        //     Vec3::Y,
                        //     Vec3::X,
                        //     atlas.get_bounds("random_thing").unwrap(),
                        // ));
                    }

                    if world.block_at(world_position - GlobalPosition::Z).is_none() {
                        quads.push(Quad::new(
                            (world_position + GlobalPosition::Y).into(),
                            -Vec3::Y,
                            Vec3::X,
                            atlas.get_bounds("random_thing").unwrap(),
                        ));
                    }

                    if world.block_at(world_position + GlobalPosition::X).is_none() {
                        quads.push(Quad::new(
                            (world_position + GlobalPosition::X).into(),
                            Vec3::Z,
                            Vec3::Y,
                            atlas.get_bounds("random_thing").unwrap(),
                        ));
                    }

                    if world.block_at(world_position - GlobalPosition::X).is_none() {
                        quads.push(Quad::new(
                            (world_position + GlobalPosition::Y).into(),
                            Vec3::Z,
                            -Vec3::Y,
                            atlas.get_bounds("random_thing").unwrap(),
                        ));
                    }

                    if world.block_at(world_position + GlobalPosition::Y).is_none() {
                        quads.push(Quad::new(
                            (world_position + GlobalPosition::Y + GlobalPosition::X).into(),
                            Vec3::Z,
                            -Vec3::X,
                            atlas.get_bounds("random_thing").unwrap(),
                        ));
                    }

                    if world.block_at(world_position - GlobalPosition::Y).is_none() {
                        quads.push(Quad::new(
                            world_position.into(),
                            Vec3::Z,
                            Vec3::X,
                            atlas.get_bounds("random_thing").unwrap(),
                        ));
                    }
                }
            }
        }
    }

    quads
}

fn write_quads_to_obj(path: PathBuf, quads: &[Quad]) {
    let size_multipliers = [
        (0.0, 1.0),
        (1.0, 1.0),
        (1.0, 0.0),
        (1.0, 0.0),
        (0.0, 0.0),
        (0.0, 1.0),
    ];

    let file = File::create(path).unwrap();
    let mut writer = BufWriter::new(file);

    let mut vertices = Vec::new();
    let mut normals = Vec::new();

    for quad in quads {
        for size_multiplier in &size_multipliers {
            let position = quad.position;
            let tangent = quad.tangent.normalize() * quad.tangent.length() * size_multiplier.1;
            let bitangent =
                quad.bitangent.normalize() * quad.bitangent.length() * size_multiplier.0;

            vertices.push(position + tangent + bitangent);
            normals.push(quad.bitangent.normalize().cross(quad.tangent.normalize()));
        }
    }

    for vertex in &vertices {
        writeln!(writer, "v {} {} {}", vertex.x, vertex.y, vertex.z).unwrap();
    }

    for normal in &normals {
        writeln!(writer, "n {} {} {}", normal.x, normal.y, normal.z).unwrap();
    }

    for index in 0..(vertices.len() / 3) {
        let x = (index * 3) + 1;
        let y = (index * 3) + 2;
        let z = (index * 3) + 3;

        writeln!(writer, "f {}//{} {}//{} {}//{}", x, x, y, y, z, z).unwrap();
        writeln!(writer, "f {}//{} {}//{} {}//{}", x, x, y, y, z, z).unwrap();
        writeln!(writer, "f {}//{} {}//{} {}//{}", x, x, y, y, z, z).unwrap();
    }
}
