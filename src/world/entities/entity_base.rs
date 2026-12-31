use crate::{
    math::Vec3,
    resources::ResourcesManager,
    world::{
        Aabb, Chunk, Planet,
        particles::ParticlesManager
    }
};

pub struct EntityProperties {
    pub id: hecs::Entity,

    pub position: Vec3,

    pub light_level: u8,
    pub need_removed: bool,
}

impl EntityProperties {
    pub fn new(id: hecs::Entity, position: Vec3) -> Self {
        Self {
            id,

            position,

            light_level: 0,
            need_removed: false,
        }
    }
}

pub struct EntityUpdateArgs<'a> {
    pub tick: u32,
    pub chunk: Option<&'a Chunk>,
    pub planet: &'a Planet,
    pub particles_manager: &'a mut ParticlesManager,
    pub cubes_vec: &'a mut Vec<Aabb>,
}

pub struct EntityCreateArgs<'a> {
    resources: &'a ResourcesManager,
}
