use crate::world::{
        blocks::block_registry, items::ItemIdState, world_gen::biomes::BiomeBase
    };


pub struct DesertBiome {
}

impl BiomeBase for DesertBiome {
    fn get_surface_block(&self) -> ItemIdState {
        block_registry::get().sand
    }

    fn get_underground_block(&self) -> ItemIdState {
        block_registry::get().sandstone
    }

    fn get_surface_decorations(&self) -> ItemIdState {
        block_registry::get().dead_bush
    }
}

impl DesertBiome {
    pub fn new() -> Self {
        Self {

        }
    }

    pub fn start(&mut self) {
    }
}
