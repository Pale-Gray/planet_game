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

    pub fn set_block(&mut self, position: LocalPosition, block_name: String) {
        self.data.set(Self::index(position), block_name);
    }

    pub fn get_block(&self, position: LocalPosition) -> Option<&String> {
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

    pub fn block_at(&self, position: GlobalPosition) -> Option<&String> {
        self.chunks
            .get(&position.into())?
            .get_block(position.into())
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
