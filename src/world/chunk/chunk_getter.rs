use std::sync::Arc;
use crate::math::Vec3i;
use crate::world::{Chunk, ChunksManager};


pub struct ChunkGetter {
    pub chunk: Option<Arc<Chunk>>,

    last_chunk_pos: Vec3i,
    first_time: bool,
}

impl ChunkGetter {
    pub fn new() -> Self {
        Self {
            chunk: None,

            last_chunk_pos: Vec3i::ZERO,
            first_time: true,
        }
    }

    //pub fn new_set(chunk: Arc<Chunk>) -> Self {
    //    let pos = chunk.position;

    //    Self {
    //        chunk: Some(chunk),

    //        last_chunk_pos: pos,
    //        first_time: false,
    //    }
    //}

    pub fn change(&mut self, chunk_pos: Vec3i, chunks_manager: &ChunksManager) -> &Option<Arc<Chunk>> {
        if self.last_chunk_pos != chunk_pos || self.first_time {
            self.chunk = chunks_manager.get_chunk(chunk_pos);
        }

        self.last_chunk_pos = chunk_pos;
        self.first_time = false;

        return &self.chunk;
    }
}
