use crate::{math::Vec3, world::Aabb};


const GRAVITY: f32 = 9.83 * 2.0;

pub struct Physics {
    pub gravity_multiplier: f32,
    pub friction: f32,
    pub on_ground: bool,

    pub aabb: Aabb,
    pub velocity: Vec3,

    pub aabb_offset: Vec3,
}

impl Default for Physics {
    fn default() -> Self {
        Self {
            gravity_multiplier: 0.983,
            friction: 0.15,
            on_ground: false,

            aabb: Aabb::new(0.0, 0.0, 0.0, 0.5, 0.5, 0.5),
            velocity: Vec3::ZERO,

            aabb_offset: Vec3::ZERO,
        }
    }
}
