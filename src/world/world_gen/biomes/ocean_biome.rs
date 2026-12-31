use crate::world::{blocks::block_registry, items::ItemIdState, world_gen::biomes::BiomeBase};


pub struct OceanBiome {

}

impl BiomeBase for OceanBiome {
    fn get_surface_block(&self) -> ItemIdState {
        block_registry::get().sand
    }

    fn get_underground_block(&self) -> ItemIdState {
        block_registry::get().sand
    }

    fn get_surface_decorations(&self) -> ItemIdState {
        block_registry::get().water_block
    }
}

impl OceanBiome {
    pub fn new() -> Self {
        Self {
        }
    }

    pub fn start(&mut self) {
    }
}
