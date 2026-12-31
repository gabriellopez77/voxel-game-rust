use crate::world::{
        blocks::block_registry, items::ItemIdState, world_gen::biomes::BiomeBase
    };


pub struct SnowMountainsBiome {
}

impl BiomeBase for SnowMountainsBiome {
    fn get_surface_block(&self) -> ItemIdState {
        block_registry::get().snow_block
    }

    fn get_underground_block(&self) -> ItemIdState {
        block_registry::get().stone
    }

    fn get_surface_decorations(&self) -> ItemIdState {
        block_registry::get().snow_layer
    }
}

impl SnowMountainsBiome {
    pub fn new() -> Self {
        Self {

        }
    }

    pub fn start(&mut self) {
    }
}
