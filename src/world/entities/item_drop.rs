use std::{cell::RefCell, rc::Rc};

use rand::RngExt;

use crate::{
    math::{self, Color4b, Transform, Vec3}, render::{EntitiesRenderer, GlobalRenderer, Mesh}, resources::ResourcesManager, world::{
        Aabb,
        blocks::{BlockIdState, block_registry},
        entities::{EntityBase, EntityProperties, EntityTypes, EntityUpdateArgs},
    }
};


pub struct ItemDrop {
    pub properties: EntityProperties,

    life: u32,

    id_state: BlockIdState,
    mesh: Option<Rc<RefCell<Mesh>>>,

    mesh_scale: Vec3,
    ground_transform: Transform,
}

impl EntityBase for ItemDrop {
    fn get_properties(&mut self) -> &mut EntityProperties { &mut self.properties }

    fn get_type(&self) -> EntityTypes { EntityTypes::ItemDrop }

    fn start(&mut self, resources: &mut ResourcesManager) {
        let model = block_registry::get().get(self.id_state).get_model(self.id_state.state);

        let (scale, mesh) = model.get_mesh();
        self.mesh = Some(mesh);

        self.ground_transform = model.display_info.ground;
        self.properties.transform.set_scale(self.ground_transform.scale);

        self.mesh_scale = scale * self.ground_transform.scale / 2.0;
    }

    fn tick(&mut self, args: &mut EntityUpdateArgs) {
        self.life += 1;

        if self.life > math::ticks_from_seconds(10.0) {
            self.properties.need_removed = true;
        }

        self.properties.apply_gravity();
        self.properties.process_collision(3.0, args);

        let mut pos = self.properties.aabb.get_center() + self.ground_transform.position;
        pos.y += (self.life as f32 * 0.1).cos() * 0.1 + 0.1;

        self.properties.transform.set_position(pos - self.mesh_scale);
        self.properties.transform.set_rotation(self.ground_transform.rotation + Vec3::new(0.0, self.life as f32 * 2.5, 0.0));
    }

    fn draw(&mut self, tick_alpha: f32, renderer: &mut EntitiesRenderer, global_renderer: &mut GlobalRenderer) {
        let transform = self.properties.transform.get_transform(tick_alpha);
        let matrix = transform.to_matrix_origin(self.mesh_scale);

        renderer.add_item_model(matrix, self.properties.light_level, self.mesh.clone().unwrap());
    }
}

impl ItemDrop {
    pub fn new(position: Vec3, id_state: BlockIdState) -> Self {
        let mut properties = EntityProperties::default();
        properties.aabb = Aabb::new(0.0, 0.0, 0.0, 0.25, 0.25, 0.25).clone_movev(position - 0.25 / 2.0);

        Self {
            properties,

            life: 0,

            id_state,
            mesh: None,

            mesh_scale: Vec3::ZERO,
            ground_transform: Transform::new(),
        }
    }

    pub fn new_from_block_break(global_block: Vec3, id_state: BlockIdState) -> Self {
        let mut item_drop = Self::new(global_block + 0.5, id_state);
        item_drop.properties.velocity = Vec3::new(
            rand::rng().random_range(-1.0..=1.0),
            rand::rng().random_range(0.1..=1.0),
            rand::rng().random_range(-1.0..=1.0),
        ) * rand::rng().random_range(0.0..=7.0);

        return item_drop;
    }
}
