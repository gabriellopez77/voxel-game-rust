use std::sync::Arc;

use crate::{
    resources::{ItemBlockModel, ResourcesManager}, world::player::PlayerInventory
};


pub struct ItemCreationArgs<'a> {
    pub internal_name: &'static str,
    pub name: &'static str,
    pub resources: &'a ResourcesManager,
    pub inventory: &'a mut PlayerInventory,
}

pub trait ItemCreation {
    type ItemType;

    fn new(args: &mut ItemCreationArgs) -> Self::ItemType;
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct ItemIdState {
    pub id: u16,
    pub state: u8,
}

impl ItemIdState {
    pub const AIR: Self = Self { id: 0, state: 0 };

    pub fn new(id: u16, state: u8) -> Self {
        Self {
            id,
            state
        }
    }
}

pub struct ItemBaseProperties {
    pub internal_name: &'static str,
    pub name: &'static str,
    pub id_state: ItemIdState,
    pub model: Arc<ItemBlockModel>,
    pub is_block: bool,
}
