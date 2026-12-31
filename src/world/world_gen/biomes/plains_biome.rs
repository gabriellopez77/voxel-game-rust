use crate::world::{
        blocks::block_registry, items::ItemIdState, world_gen::biomes::BiomeBase,
    };


pub struct PlainsBiome {

}

impl BiomeBase for PlainsBiome {
    fn get_surface_block(&self) -> ItemIdState {
        block_registry::get().grass_block
    }

    fn get_underground_block(&self) -> ItemIdState {
        block_registry::get().stone
    }

    fn get_surface_decorations(&self) -> ItemIdState {
        block_registry::get().short_grass
    }
}

impl PlainsBiome {
    pub fn new() -> Self {
        Self {

        }
    }

    pub fn start(&mut self) {
    }
}
