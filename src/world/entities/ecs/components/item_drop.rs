use crate::{
    math::{self, Transform, Vec3},
    world::{
        items::ItemIdState,
        Aabb, blocks::block_registry,
        entities::{
            EntityProperties,
            EntityUpdateArgs,
            ecs::components::{ItemModelRender, Physics}
        }
    }
};

pub struct ItemDrop {
    pub id_state: ItemIdState,

    pub life: i32,
    pub count: i32,

    pub ground_transform: Transform,
}

impl ItemDrop {
    pub fn new_from_player_head(world: &mut hecs::World, dir: Vec3, position: Vec3, id_state: ItemIdState) -> EntityProperties {
        let model = block_registry::get().get(id_state).get_default_model();

        let item_drop = ItemDrop {
            id_state,

            life: math::ticks_from_seconds(10.0) as i32,
            count: 1,

            ground_transform: model.display_info.ground,
        };

        let mut physics_component = Physics::default();
        physics_component.aabb = Aabb::new(0.0, 0.0, 0.0, 0.25, 0.25, 0.25);
        physics_component.velocity = dir * 7.0;
        physics_component.aabb_offset = Vec3::new(-0.25 / 2.0, 0.0, -0.25 / 2.0);

        let entity_id = world.spawn((item_drop, physics_component, ItemModelRender::new(model.get_mesh())));

        return EntityProperties::new(entity_id, position);
    }

    pub fn new_from_block_break(world: &mut hecs::World, global_block: Vec3, id_state: ItemIdState) -> EntityProperties {
        let model = block_registry::get().get(id_state).get_default_model();

        let item_drop = ItemDrop {
            id_state,

            life: math::ticks_from_seconds(10.0) as i32,
            count: 1,

            ground_transform: model.display_info.ground,
        };

        let mut physics_component = Physics::default();
        physics_component.aabb = Aabb::new(0.0, 0.0, 0.0, 0.25, 0.25, 0.25);
        physics_component.velocity = Vec3::random_dir() * math::rand_range_f32(0.0, 7.0);
        physics_component.aabb_offset = Vec3::new(-0.25 / 2.0, 0.0, -0.25 / 2.0);

        let entity_id = world.spawn((item_drop, physics_component, ItemModelRender::new(model.get_mesh())));

        return EntityProperties::new(entity_id, global_block + 0.5);
    }

    pub fn tick(world: &mut hecs::World, entity: &mut EntityProperties) {
        if let Ok((item_drop, render)) = world.query_one_mut::<(&mut ItemDrop, &mut ItemModelRender)>(entity.id) {
            item_drop.life -= 1;

            if item_drop.life <= 0 {
                entity.need_removed = true;
            }

            let mut offset = item_drop.ground_transform.position - item_drop.ground_transform.scale / 2.0;
            offset.y = (item_drop.life as f32 * 0.1).cos() * 0.1 + 0.1;

            let mut rotation = item_drop.ground_transform.rotation;
            rotation.y += item_drop.life as f32 * 2.5;

            render.transform.set_position(entity.position + offset);
            render.transform.set_rotation(rotation);
            render.transform.set_scale(item_drop.ground_transform.scale);
            render.count = item_drop.count;
        }
    }
}

fn collision_response(world: &mut hecs::World, a: hecs::Entity, b: hecs::Entity) {

}
