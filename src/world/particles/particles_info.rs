use crate::{
    game::Game, math::{self, InterporlatedTransform, Vec3}, resources::TexCoords, world::Chunk,
};


pub trait ParticlesBehavior {
    fn tick(&self, particle: &mut ParticlesInfo, chunk: Option<&Chunk>);
}

pub struct ParticlesInfo {
    pub transform: InterporlatedTransform,
    pub velocity: Vec3,
    pub coords: TexCoords,
    pub light_levels: u8,
    pub life: u32,
}

impl ParticlesInfo {
    pub const FRICTION: f32 = 6.0;
    pub const GRAVITY: f32 = 15.0;

    pub fn new() -> Self {
        Self {
            transform: InterporlatedTransform::new(),
            velocity: Vec3::ZERO,
            coords: TexCoords::DEFAULT,
            light_levels: 0,
            life: 0,
        }
    }

    pub fn update_velocity_x(&mut self, friction: f32) {
        self.velocity.x -= self.velocity.x * (friction * Game::FIXED_DT);
    }

    pub fn update_velocity_y(&mut self, friction: f32) {
        self.velocity.y -= self.velocity.y * (friction * Game::FIXED_DT);
    }

    pub fn update_velocity_z(&mut self, friction: f32) {
        self.velocity.z -= self.velocity.z * (friction * Game::FIXED_DT);
    }

    pub fn add_gravity(&mut self) {
        self.velocity.y -= Self::GRAVITY * Game::FIXED_DT;
    }

    pub fn update_position(&mut self) {
        if self.velocity.x.abs() < math::EPSILON { self.velocity.x = 0.0 }
        if self.velocity.y.abs() < math::EPSILON { self.velocity.y = 0.0 }
        if self.velocity.z.abs() < math::EPSILON { self.velocity.z = 0.0 }

        self.transform.set_position(self.transform.get_position() + self.velocity * Game::FIXED_DT);
    }
}
