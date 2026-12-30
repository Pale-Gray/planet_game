use std::collections::HashMap;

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
