use strum::IntoEnumIterator;

use crate::{
    math::Vec3, resources::{ItemBlockModel, item_block_model::{RotateAxis, RotateDegrees}}, world::{
        blocks::{
            BlockBehaviors, BlockProperties, block_behaviors::PlaceBlockArgs, block_states::{Axis, BlockStates, BlockStatesTypes, SubBlockState},
        }, items::{ItemCreation, ItemCreationArgs, ItemIdState},
    }
};


pub struct DefaultLog {
    properties: BlockProperties,

    axis_x_model: ItemBlockModel,
    axis_z_model: ItemBlockModel,
}

impl BlockBehaviors for DefaultLog {
    fn get_properties(&self) -> &BlockProperties {
        &self.properties
    }

    fn get_model(&self, state: u8) -> &ItemBlockModel {
        let states = self.properties.states.get_from_idx(state);

        if states.has_one(BlockStatesTypes::Axis(Axis::X)) {
            return &self.axis_x_model
        }
        else if states.has_one(BlockStatesTypes::Axis(Axis::Z)) {
            return &self.axis_z_model
        }
        else {
            return self.properties.get_model()
        }
    }

    fn place_block(&self, args: &PlaceBlockArgs) -> ItemIdState {
        let axis = if args.hit_normal == Vec3::new(0.0, 0.0, -1.0) { Axis::Z }
        else if args.hit_normal == Vec3::new(0.0, 0.0, 1.0) { Axis::Z }
        else if args.hit_normal == Vec3::new(-1.0, 0.0, 0.0) { Axis::X }
        else if args.hit_normal == Vec3::new(1.0, 0.0, 0.0) { Axis::X }
        else { Axis::Y };

        return ItemIdState::new(
            self.properties.base_properties.id_state.id,
            self.properties.states.get_idx(&[BlockStatesTypes::Axis(axis)]).unwrap()
        );
    }
}

impl ItemCreation for DefaultLog {
    type ItemType = Self;

    fn new(args: &mut ItemCreationArgs) -> Self {
        let mut states = BlockStates::new();

        for axis in Axis::iter() {
            states.add(SubBlockState::new(vec![
                BlockStatesTypes::Axis(axis),
            ]));
        }

        let mut properties = BlockProperties::new_states(args, states.get_idx(&[BlockStatesTypes::Axis(Axis::Y)]).unwrap(), states);
        properties.can_replace = false;
        properties.light_filter = 15;
        args.inventory.register_creative_item(properties.base_properties);

        let center = Vec3::from1(8.0);
        let base_model = args.resources.models_manager.get_model(args.internal_name);

        Self {
            properties,

            axis_x_model: base_model.rotate_clone(center, RotateAxis::Z, RotateDegrees::Pos90),
            axis_z_model: base_model.rotate_clone(center, RotateAxis::X, RotateDegrees::Pos90),
        }
    }
}
