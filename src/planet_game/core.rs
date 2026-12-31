use std::collections::HashMap;

use glam::Vec3;

use crate::planet_game::{
    compression::Palette,
    positioning::{ChunkPosition, GlobalPosition, LocalPosition},
};

const CHUNK_SIZE: usize = 16;
const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

pub struct Chunk {
    position: ChunkPosition,
    data: Palette<String>,
}

impl Chunk {
    pub fn new(position: ChunkPosition) -> Self {
        Self {
            position,
            data: Palette::new(CHUNK_VOLUME),
        }
    }

    pub fn set_block(&mut self, position: LocalPosition, block: Option<&Block>) {
        // self.data.set(Self::index(position), block_name);
        if let Some(block) = block {
            self.data.set(Self::index(position), block.id.clone());
        } else {
            self.data.remove(Self::index(position));
        }
    }

    pub fn get_block_id(&self, position: LocalPosition) -> Option<&String> {
        self.data.get(Self::index(position))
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

    pub fn block_at(&self, position: GlobalPosition) -> Option<&String> {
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
}

pub struct Block {
    id: String,
    implementation: Box<dyn BlockImplementation>,
}

impl Block {
    pub fn new<T: BlockImplementation + 'static>(id: &str) -> Self {
        Block {
            id: id.to_string(),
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
    top_texture_name: String,
    bottom_texture_name: String,
    front_texture_name: String,
    right_texture_name: String,
    back_texture_name: String,
    left_texture_name: String,
}

impl Default for Cube {
    fn default() -> Self {
        Self {
            start: Vec3::ZERO,
            end: Vec3::ZERO,
            rotation: Vec3::ZERO,
            top_texture_name: String::new(),
            bottom_texture_name: String::new(),
            front_texture_name: String::new(),
            right_texture_name: String::new(),
            back_texture_name: String::new(),
            left_texture_name: String::new(),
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

    pub fn start(&self) -> Vec3 {
        self.start
    }

    pub fn end(&self) -> Vec3 {
        self.end
    }

    pub fn rotation(&self) -> Vec3 {
        self.rotation
    }

    pub fn texture_name(&self, face: Face) -> String {
        match face {
            Face::Top => self.top_texture_name.clone(),
            Face::Bottom => self.bottom_texture_name.clone(),
            Face::Front => self.front_texture_name.clone(),
            Face::Right => self.right_texture_name.clone(),
            Face::Back => self.back_texture_name.clone(),
            Face::Left => self.left_texture_name.clone(),
            _ => String::new(),
        }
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

    pub fn with_texture(&mut self, face: Face, name: &str) -> &mut Self {
        match face {
            Face::Top => self.cube.top_texture_name = name.to_string(),
            Face::Bottom => self.cube.top_texture_name = name.to_string(),
            Face::Front => self.cube.front_texture_name = name.to_string(),
            Face::Right => self.cube.right_texture_name = name.to_string(),
            Face::Back => self.cube.back_texture_name = name.to_string(),
            Face::Left => self.cube.left_texture_name = name.to_string(),
            Face::All => {
                self.cube.top_texture_name = name.to_string();
                self.cube.bottom_texture_name = name.to_string();
                self.cube.front_texture_name = name.to_string();
                self.cube.right_texture_name = name.to_string();
                self.cube.back_texture_name = name.to_string();
                self.cube.left_texture_name = name.to_string();
            }
            Face::Sides => {
                self.cube.front_texture_name = name.to_string();
                self.cube.right_texture_name = name.to_string();
                self.cube.back_texture_name = name.to_string();
                self.cube.left_texture_name = name.to_string();
            }
            Face::TopAndBottom => {
                self.cube.top_texture_name = name.to_string();
                self.cube.bottom_texture_name = name.to_string();
            }
        }

        self
    }

    pub fn build(&self) -> Cube {
        self.cube.clone()
    }
}
