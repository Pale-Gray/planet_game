use std::{collections::HashMap, fmt::Display};

use glam::{IVec2, Vec2, Vec3};

use crate::{
    planet_game::{
        compression::Palette,
        positioning::{ChunkPosition, GlobalPosition, LocalPosition},
    },
    rendering::{AtlasBounds, AtlasTags},
};

#[derive(Clone, Copy)]
pub enum AbsoluteDirection {
    Up,
    Down,
    Front,
    Back,
    Left,
    Right,
    Other,
}

impl Display for AbsoluteDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            Self::Up => write!(f, "Up"),
            Self::Down => write!(f, "Down"),
            Self::Left => write!(f, "Left"),
            Self::Right => write!(f, "Right"),
            Self::Back => write!(f, "Back"),
            Self::Front => write!(f, "Front"),
            Self::Other => write!(f, "Other"),
        }
    }
}

impl From<AbsoluteDirection> for Vec3 {
    fn from(dir: AbsoluteDirection) -> Self {
        match dir {
            AbsoluteDirection::Up => Vec3::Z,
            AbsoluteDirection::Down => Vec3::NEG_Z,
            AbsoluteDirection::Back => Vec3::Y,
            AbsoluteDirection::Front => Vec3::NEG_Y,
            AbsoluteDirection::Left => Vec3::NEG_X,
            AbsoluteDirection::Right => Vec3::X,
            AbsoluteDirection::Other => Vec3::ZERO,
        }
    }
}

impl From<Vec3> for AbsoluteDirection {
    fn from(vec: Vec3) -> Self {
        match vec {
            Vec3::X => Self::Right,
            Vec3::Y => Self::Back,
            Vec3::Z => Self::Up,
            Vec3::NEG_X => Self::Left,
            Vec3::NEG_Y => Self::Front,
            Vec3::NEG_Z => Self::Down,
            _ => Self::Other,
        }
    }
}

#[derive(Clone, Copy)]
#[repr(C, packed)]
pub struct Quad {
    pub position: Vec3,
    pub tangent: Vec3,
    pub bitangent: Vec3,
    pub rotation_state: i32,
    pub texture_position: IVec2,
    pub texture_size: IVec2,
}

impl Quad {
    pub fn new(
        position: Vec3,
        tangent: Vec3,
        bitangent: Vec3,
        texture_location: AtlasBounds,
    ) -> Self {
        Self {
            position,
            tangent,
            bitangent,
            rotation_state: texture_location.rotation_state as i32,
            texture_position: texture_location.position,
            texture_size: texture_location.size,
        }
    }

    pub fn moved_to(mut self, position: Vec3) -> Self {
        let pos = self.position;

        self.position = pos + position;

        self
    }

    pub fn normal(&self) -> Vec3 {
        self.bitangent.normalize().cross(self.tangent.normalize())
    }

    pub fn is_along_direction_plane(&self, direction: AbsoluteDirection) -> bool {
        match direction {
            AbsoluteDirection::Up => self.position.z == 1.0 && self.normal() == Vec3::Z,
            AbsoluteDirection::Down => self.position.z == 0.0 && self.normal() == Vec3::NEG_Z,
            AbsoluteDirection::Right => self.position.x == 1.0 && self.normal() == Vec3::X,
            AbsoluteDirection::Left => self.position.x == 0.0 && self.normal() == Vec3::NEG_X,
            AbsoluteDirection::Back => self.position.y == 1.0 && self.normal() == Vec3::Y,
            AbsoluteDirection::Front => self.position.y == 0.0 && self.normal() == Vec3::NEG_Y,
            _ => false,
        }
    }
}

const CHUNK_SIZE: usize = 16;
const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

pub struct Chunk {
    position: ChunkPosition,
    data: Palette<&'static str>,
}

impl Chunk {
    pub fn new(position: ChunkPosition) -> Self {
        Self {
            position,
            data: Palette::new(CHUNK_VOLUME),
        }
    }

    pub fn set_block(&mut self, position: LocalPosition, block: Option<&Block>) {
        if let Some(block) = block {
            self.data.set(Self::index(position), block.id);
        } else {
            self.data.remove(Self::index(position));
        }
    }

    pub fn get_block_id(&self, position: LocalPosition) -> Option<&str> {
        self.data.get(Self::index(position)).copied()
    }

    fn index(position: LocalPosition) -> usize {
        position.x as usize
            + (position.y as usize * CHUNK_SIZE)
            + (position.z as usize * CHUNK_SIZE * CHUNK_SIZE)
    }
}

pub struct World {
    chunks: HashMap<ChunkPosition, Chunk>,
}

impl World {
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
        }
    }

    pub fn chunks(&self) -> &HashMap<ChunkPosition, Chunk> {
        &self.chunks
    }

    pub fn set_block(&mut self, block: Option<&Block>, position: GlobalPosition) {
        if let Some(chunk) = self.chunks.get_mut(&position.into()) {
            chunk.set_block(position.into(), block);
        }
    }

    pub fn block_at(&self, position: GlobalPosition) -> Option<&str> {
        self.chunks
            .get(&position.into())?
            .get_block_id(position.into())
    }

    pub fn get_chunk(&mut self, position: ChunkPosition) -> Option<&mut Chunk> {
        self.chunks.get_mut(&position)
    }

    /// note: creates a new chunk if there isn't a chunk at the position
    pub fn request_chunk(&mut self, position: ChunkPosition) -> &mut Chunk {
        if let Some(chunk) = self.chunks.get_mut(&position) {
            chunk
        } else {
            self.chunks.insert(position, Chunk::new(position));
            self.chunks.get_mut(&position).unwrap()
        }
    }
}

pub trait BlockImplementation {
    fn new() -> Self
    where
        Self: Sized;

    fn place(&self, world: &mut World, block: &Block, position: GlobalPosition) {
        world.set_block(Some(block), position);
    }

    fn destroy(&self, world: &mut World, position: GlobalPosition) {
        world.set_block(None, position);
    }

    fn get_model_cubes(&self) -> Vec<Cube> {
        Vec::new()
    }
}

pub struct Block {
    id: &'static str,
    implementation: Box<dyn BlockImplementation>,
}

impl Block {
    pub fn new<T: BlockImplementation + 'static>(id: &'static str) -> Self {
        Block {
            id,
            implementation: Box::new(T::new()),
        }
    }

    pub fn place(&self, world: &mut World, position: GlobalPosition) {
        self.implementation.place(world, self, position);
    }

    pub fn destroy(&self, world: &mut World, position: GlobalPosition) {
        self.implementation.destroy(world, position);
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn get_model_cubes(&self) -> Vec<Cube> {
        self.implementation.get_model_cubes()
    }
}

pub enum Face {
    Top,
    Bottom,
    Front,
    Right,
    Back,
    Left,
    All,
    Sides,
    TopAndBottom,
}

#[derive(Clone)]
pub struct Cube {
    start: Vec3,
    end: Vec3,
    rotation: Vec3,
    top_texture_name: &'static str,
    bottom_texture_name: &'static str,
    front_texture_name: &'static str,
    right_texture_name: &'static str,
    back_texture_name: &'static str,
    left_texture_name: &'static str,
}

impl Default for Cube {
    fn default() -> Self {
        Self {
            start: Vec3::ZERO,
            end: Vec3::ONE,
            rotation: Vec3::ZERO,
            top_texture_name: "",
            bottom_texture_name: "",
            front_texture_name: "",
            right_texture_name: "",
            back_texture_name: "",
            left_texture_name: "",
        }
    }
}

impl Cube {
    pub fn builder() -> CubeBuilder {
        CubeBuilder::new()
    }

    pub fn builder_from_cube(cube: &Cube) -> CubeBuilder {
        CubeBuilder { cube: cube.clone() }
    }

    pub fn position(&self) -> Vec3 {
        self.start
    }

    pub fn size(&self) -> Vec3 {
        (self.end - self.start).abs()
    }

    pub fn start(&self) -> Vec3 {
        self.start
    }

    pub fn end(&self) -> Vec3 {
        self.end
    }

    pub fn rotation(&self) -> Vec3 {
        self.rotation
    }

    pub fn texture_name(&self, face: Face) -> &'static str {
        match face {
            Face::Top => self.top_texture_name,
            Face::Bottom => self.bottom_texture_name,
            Face::Front => self.front_texture_name,
            Face::Right => self.right_texture_name,
            Face::Back => self.back_texture_name,
            Face::Left => self.left_texture_name,
            _ => "",
        }
    }

    pub fn get_quads(&self, atlas_tags: &AtlasTags) -> Vec<Quad> {
        [
            // front quad
            Quad::new(
                Vec3::new(self.start.x, self.start.y, self.start.z),
                Vec3::new(0.0, 0.0, self.end.z - self.start.z),
                Vec3::new(self.end.x - self.start.x, 0.0, 0.0),
                atlas_tags
                    .get_bounds(self.front_texture_name)
                    .unwrap()
                    .moved_relative(Vec2::new(self.start.x, 1.0 - self.end.z))
                    .scaled_relative(Vec2::new(
                        self.end.x - self.start.x,
                        self.end.z - self.start.z,
                    )),
            ),
            // right quad
            Quad::new(
                Vec3::new(self.end.x, self.start.y, self.start.z),
                Vec3::new(0.0, 0.0, self.end.z - self.start.z),
                Vec3::new(0.0, self.end.y - self.start.y, 0.0),
                atlas_tags
                    .get_bounds(self.right_texture_name)
                    .unwrap()
                    .moved_relative(Vec2::new(self.start.y, 1.0 - self.end.z))
                    .scaled_relative(Vec2::new(
                        self.end.y - self.start.y,
                        self.end.z - self.start.z,
                    )),
            ),
            // back quad
            Quad::new(
                Vec3::new(self.end.x, self.end.y, self.start.z),
                Vec3::new(0.0, 0.0, self.end.z - self.start.z),
                Vec3::new(-(self.end.x - self.start.x), 0.0, 0.0),
                atlas_tags
                    .get_bounds(self.back_texture_name)
                    .unwrap()
                    .moved_relative(Vec2::new(1.0 - self.end.x, 1.0 - self.end.z))
                    .scaled_relative(Vec2::new(
                        self.end.y - self.start.y,
                        self.end.z - self.start.z,
                    )),
            ),
            // left quad
            Quad::new(
                Vec3::new(self.start.x, self.end.y, self.start.z),
                Vec3::new(0.0, 0.0, self.end.z - self.start.z),
                Vec3::new(0.0, -(self.end.y - self.start.y), 0.0),
                atlas_tags
                    .get_bounds(self.left_texture_name)
                    .unwrap()
                    .moved_relative(Vec2::new(1.0 - self.end.y, 1.0 - self.end.z))
                    .scaled_relative(Vec2::new(
                        self.end.y - self.start.y,
                        self.end.z - self.start.z,
                    )),
            ),
            // top quad
            Quad::new(
                Vec3::new(self.start.x, self.start.y, self.end.z),
                Vec3::new(0.0, self.end.y - self.start.y, 0.0),
                Vec3::new(self.end.x - self.start.x, 0.0, 0.0),
                atlas_tags
                    .get_bounds(self.top_texture_name)
                    .unwrap()
                    .moved_relative(Vec2::new(self.start.x, 1.0 - self.end.y))
                    .scaled_relative(Vec2::new(
                        self.end.x - self.start.x,
                        self.end.y - self.start.y,
                    ))
                    .rotated_clockwise_times(rand::random_range(0..=5)),
            ),
            // bottom quad
            Quad::new(
                Vec3::new(self.start.x, self.end.y, self.start.z),
                Vec3::new(0.0, -(self.end.y - self.start.y), 0.0),
                Vec3::new(self.end.x - self.start.x, 0.0, 0.0),
                atlas_tags
                    .get_bounds(self.bottom_texture_name)
                    .unwrap()
                    .moved_relative(Vec2::new(self.start.x, self.start.y))
                    .scaled_relative(Vec2::new(
                        self.end.x - self.start.x,
                        self.end.y - self.start.y,
                    )),
            ),
        ]
        .into_iter()
        .collect()
    }
}

pub struct CubeBuilder {
    cube: Cube,
}

impl CubeBuilder {
    fn new() -> Self {
        Self {
            cube: Cube::default(),
        }
    }

    pub fn with_start(&mut self, start: Vec3) -> &mut Self {
        self.cube.start = start;

        self
    }

    pub fn with_end(&mut self, end: Vec3) -> &mut Self {
        self.cube.end = end;

        self
    }

    pub fn with_rotation(&mut self, rotation: Vec3) -> &mut Self {
        self.cube.rotation = rotation;

        self
    }

    pub fn with_texture(&mut self, face: Face, name: &'static str) -> &mut Self {
        match face {
            Face::Top => self.cube.top_texture_name = name,
            Face::Bottom => self.cube.top_texture_name = name,
            Face::Front => self.cube.front_texture_name = name,
            Face::Right => self.cube.right_texture_name = name,
            Face::Back => self.cube.back_texture_name = name,
            Face::Left => self.cube.left_texture_name = name,
            Face::All => {
                self.cube.top_texture_name = name;
                self.cube.bottom_texture_name = name;
                self.cube.front_texture_name = name;
                self.cube.right_texture_name = name;
                self.cube.back_texture_name = name;
                self.cube.left_texture_name = name;
            }
            Face::Sides => {
                self.cube.front_texture_name = name;
                self.cube.right_texture_name = name;
                self.cube.back_texture_name = name;
                self.cube.left_texture_name = name;
            }
            Face::TopAndBottom => {
                self.cube.top_texture_name = name;
                self.cube.bottom_texture_name = name;
            }
        }

        self
    }

    pub fn build(&self) -> Cube {
        self.cube.clone()
    }
}
