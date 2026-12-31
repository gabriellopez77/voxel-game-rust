use crate::{
    render::chunks_renderer::ChunkRendererType,
    resources::ItemBlockModel,
    world::{
        blocks::block_states::BlockStates,
        items::*
    }
};

static mut CURRENT_ID: u16 = 0;

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum BlockTypes {
    Default,
    Glass,
    Slab,
    Fluid,
    SnowLayer,
}



pub struct BlockProperties {
    pub base_properties: &'static ItemBaseProperties,

    pub states: BlockStates,


    pub can_replace: bool,
    pub light_filter: u8,
    pub light_emission: u8,
    pub renderer_type: ChunkRendererType,

}

impl PartialEq for BlockProperties {
    fn eq(&self, other: &Self) -> bool {
        self.base_properties.id_state.id == other.base_properties.id_state.id
    }
}

impl BlockProperties {
    pub fn new(args: &ItemCreationArgs) -> Self {
        // SAFETY: called only on the main thread
        let new_id = unsafe {
            let temp = CURRENT_ID;
            CURRENT_ID += 1;

            temp
        };


        Self {
            base_properties: Box::leak(Box::new(ItemBaseProperties {
                internal_name: args.internal_name,
                name: args.name,
                id_state: ItemIdState::new(new_id, 0),
                model: args.resources.models_manager.get_model(args.internal_name),
                is_block: true,
            })),

            states: BlockStates::new(),

            can_replace: false,
            light_filter: 0,
            light_emission: 0,
            renderer_type: ChunkRendererType::Opaque,
        }
    }

    pub fn new_states(args: &ItemCreationArgs, default_state: u8, states: BlockStates) -> Self {
        // SAFETY: called only on the main thread
        let new_id = unsafe {
            let temp = CURRENT_ID;
            CURRENT_ID += 1;

            temp
        };


        Self {
            base_properties: Box::leak(Box::new(ItemBaseProperties {
                internal_name: args.internal_name,
                name: args.name,
                id_state: ItemIdState::new(new_id, default_state),
                model: args.resources.models_manager.get_model(args.internal_name),
                is_block: true,
            })),

            states,

            can_replace: false,
            light_filter: 0,
            light_emission: 0,
            renderer_type: ChunkRendererType::Opaque,
        }
    }

    pub fn get_model(&self) -> &ItemBlockModel { &self.base_properties.model }
}
