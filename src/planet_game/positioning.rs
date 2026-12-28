use std::{
    fmt::Display,
    ops::{Add, Mul, Sub},
};

use glam::{IVec3, Vec3};

const CHUNK_SIZE: i32 = 16;

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
pub struct GlobalPosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl GlobalPosition {
    pub const X: Self = Self { x: 1, y: 0, z: 0 };
    pub const Y: Self = Self { x: 0, y: 1, z: 0 };
    pub const Z: Self = Self { x: 0, y: 0, z: 1 };
    pub const ZERO: Self = Self { x: 0, y: 0, z: 0 };
    pub const ONE: Self = Self { x: 1, y: 1, z: 1 };

    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

impl Display for GlobalPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl Add for GlobalPosition {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Sub for GlobalPosition {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Mul for GlobalPosition {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
        }
    }
}

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
pub struct LocalPosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl LocalPosition {
    pub const X: Self = Self { x: 1, y: 0, z: 0 };
    pub const Y: Self = Self { x: 0, y: 1, z: 0 };
    pub const Z: Self = Self { x: 0, y: 0, z: 1 };
    pub const ZERO: Self = Self { x: 0, y: 0, z: 0 };
    pub const ONE: Self = Self { x: 1, y: 1, z: 1 };

    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self {
            x: x & (CHUNK_SIZE - 1),
            y: y & (CHUNK_SIZE - 1),
            z: z & (CHUNK_SIZE - 1),
        }
    }
}

impl Display for LocalPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl Add for LocalPosition {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: (self.x + rhs.x) & (CHUNK_SIZE - 1),
            y: (self.y + rhs.y) & (CHUNK_SIZE - 1),
            z: (self.z + rhs.z) & (CHUNK_SIZE - 1),
        }
    }
}

impl Sub for LocalPosition {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: (self.x - rhs.x) & (CHUNK_SIZE - 1),
            y: (self.y - rhs.y) & (CHUNK_SIZE - 1),
            z: (self.z - rhs.z) & (CHUNK_SIZE - 1),
        }
    }
}

impl Mul for LocalPosition {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: (self.x * rhs.x) & (CHUNK_SIZE - 1),
            y: (self.y * rhs.y) & (CHUNK_SIZE - 1),
            z: (self.z * rhs.z) & (CHUNK_SIZE - 1),
        }
    }
}

impl From<GlobalPosition> for LocalPosition {
    fn from(position: GlobalPosition) -> Self {
        Self {
            x: position.x & (CHUNK_SIZE - 1),
            y: position.y & (CHUNK_SIZE - 1),
            z: position.z & (CHUNK_SIZE - 1),
        }
    }
}

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
pub struct ChunkPosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkPosition {
    pub const X: Self = Self { x: 1, y: 0, z: 0 };
    pub const Y: Self = Self { x: 0, y: 1, z: 0 };
    pub const Z: Self = Self { x: 0, y: 0, z: 1 };
    pub const ZERO: Self = Self { x: 0, y: 0, z: 0 };
    pub const ONE: Self = Self { x: 1, y: 1, z: 1 };

    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

impl Display for ChunkPosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl Add for ChunkPosition {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Sub for ChunkPosition {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Mul for ChunkPosition {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
        }
    }
}

impl From<GlobalPosition> for ChunkPosition {
    fn from(position: GlobalPosition) -> Self {
        Self {
            x: position.x >> 4,
            y: position.y >> 4,
            z: position.z >> 4,
        }
    }
}

impl From<GlobalPosition> for IVec3 {
    fn from(position: GlobalPosition) -> Self {
        Self {
            x: position.x,
            y: position.y,
            z: position.z,
        }
    }
}

impl From<LocalPosition> for IVec3 {
    fn from(position: LocalPosition) -> Self {
        Self {
            x: position.x,
            y: position.y,
            z: position.z,
        }
    }
}

impl From<ChunkPosition> for IVec3 {
    fn from(position: ChunkPosition) -> Self {
        Self {
            x: position.x,
            y: position.y,
            z: position.z,
        }
    }
}

impl From<GlobalPosition> for Vec3 {
    fn from(position: GlobalPosition) -> Self {
        Self {
            x: position.x as f32,
            y: position.y as f32,
            z: position.z as f32,
        }
    }
}

impl From<LocalPosition> for Vec3 {
    fn from(position: LocalPosition) -> Self {
        Self {
            x: position.x as f32,
            y: position.y as f32,
            z: position.z as f32,
        }
    }
}

impl From<ChunkPosition> for Vec3 {
    fn from(position: ChunkPosition) -> Self {
        Self {
            x: position.x as f32,
            y: position.y as f32,
            z: position.z as f32,
        }
    }
}

impl From<IVec3> for GlobalPosition {
    fn from(vec: IVec3) -> Self {
        Self {
            x: vec.x,
            y: vec.y,
            z: vec.z,
        }
    }
}

impl From<IVec3> for LocalPosition {
    fn from(vec: IVec3) -> Self {
        Self {
            x: vec.x & (CHUNK_SIZE - 1),
            y: vec.y & (CHUNK_SIZE - 1),
            z: vec.z & (CHUNK_SIZE - 1),
        }
    }
}

impl From<IVec3> for ChunkPosition {
    fn from(vec: IVec3) -> Self {
        Self {
            x: vec.x >> 4,
            y: vec.y >> 4,
            z: vec.z >> 4,
        }
    }
}

impl From<Vec3> for GlobalPosition {
    fn from(vec: Vec3) -> Self {
        Self {
            x: vec.x.floor() as i32,
            y: vec.y.floor() as i32,
            z: vec.z.floor() as i32,
        }
    }
}

impl From<Vec3> for LocalPosition {
    fn from(vec: Vec3) -> Self {
        Self {
            x: (vec.x.floor() as i32) & (CHUNK_SIZE - 1),
            y: (vec.y.floor() as i32) & (CHUNK_SIZE - 1),
            z: (vec.z.floor() as i32) & (CHUNK_SIZE - 1),
        }
    }
}

impl From<Vec3> for ChunkPosition {
    fn from(vec: Vec3) -> Self {
        Self {
            x: (vec.x.floor() as i32) >> 4,
            y: (vec.y.floor() as i32) >> 4,
            z: (vec.z.floor() as i32) >> 4,
        }
    }
}
