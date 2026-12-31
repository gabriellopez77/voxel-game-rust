use crate::world::items::ItemIdState;


pub trait BiomeBase {
    fn get_surface_block(&self) -> ItemIdState;
    fn get_underground_block(&self) -> ItemIdState;
    fn get_surface_decorations(&self) -> ItemIdState;
}
