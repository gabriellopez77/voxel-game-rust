use std::{collections::HashMap, sync::Arc};

use crate::{math::{Vec3, Vec3i}, world::Chunk};
use crate::world::ChunksManager;

pub struct NeighborsChunksGetter {
    pub north: Option<Arc<Chunk>>,
    pub south: Option<Arc<Chunk>>,
    pub west: Option<Arc<Chunk>>,
    pub east: Option<Arc<Chunk>>,

    pub northwest: Option<Arc<Chunk>>,
    pub northeast: Option<Arc<Chunk>>,
    pub southwest: Option<Arc<Chunk>>,
    pub southeast: Option<Arc<Chunk>>,

    chunk_pos: Vec3i,
    first_time: bool,
}

impl NeighborsChunksGetter {
    pub const EMPTY: Self = Self {
        north: None,
        south: None,
        west: None,
        east: None,

        northwest: None,
        northeast: None,
        southwest: None,
        southeast: None,

        chunk_pos: Vec3i::ZERO,
        first_time: true,
    };

    pub fn new(chunks: &HashMap<Vec3i, Option<Arc<Chunk>>>, pos: Vec3i, corners: bool) -> Self {
        let mut neighbors = Self {
            north: None,
            south: None,
            west: None,
            east: None,

            northwest: None,
            northeast: None,
            southwest: None,
            southeast: None,

            chunk_pos: Vec3i::ZERO,
            first_time: true,
        };

        neighbors.change(chunks, pos, corners);
        neighbors
    }

    pub fn change(&mut self, chunks: &HashMap<Vec3i, Option<Arc<Chunk>>>, pos: Vec3i, corners: bool) {
        if self.chunk_pos != pos || self.first_time {
            self.first_time = false;

            self.north = Self::get(chunks, Vec3i::new(pos.x, pos.y, pos.z - 1));
            self.south = Self::get(chunks, Vec3i::new(pos.x, pos.y, pos.z + 1));
            self.west = Self::get(chunks, Vec3i::new(pos.x - 1, pos.y, pos.z));
            self.east = Self::get(chunks, Vec3i::new(pos.x + 1, pos.y, pos.z));

            if corners {
                self.northwest = Self::get(chunks, Vec3i::new(pos.x - 1, pos.y, pos.z - 1));
                self.northeast = Self::get(chunks, Vec3i::new(pos.x + 1, pos.y, pos.z - 1));
                self.southwest = Self::get(chunks, Vec3i::new(pos.x - 1, pos.y, pos.z + 1));
                self.southeast = Self::get(chunks, Vec3i::new(pos.x + 1, pos.y, pos.z + 1));
            }
        }

        self.chunk_pos = pos;
    }

    fn get(chunks: &HashMap<Vec3i, Option<Arc<Chunk>>>, pos: Vec3i) -> Option<Arc<Chunk>> {
        if let Some(chunk) = chunks.get(&pos) {
            return chunk.clone();
        }

        return None;
    }
}
