use crate::{
    game::Game,
    math::{self, InterporlatedTransform, Vec3},
    render::{EntitiesRenderer, GlobalRenderer},
    resources::ResourcesManager,
    world::{
        Aabb,
        Chunk,
        Planet,
        particles::ParticlesManager
    }
};


pub enum EntityTypes {
    Player,
    ItemDrop,
}

pub trait EntityBase {
    fn get_properties(&mut self) -> &mut EntityProperties;
    fn get_type(&self) -> EntityTypes;

    fn start(&mut self, resources: &mut ResourcesManager);
    fn tick(&mut self, args: &mut EntityUpdateArgs);
    fn draw(&mut self, tick_alpha: f32, renderer: &mut EntitiesRenderer, global_renderer: &mut GlobalRenderer);
}

pub struct EntityUpdateArgs<'a> {
    pub tick: u32,
    pub chunk: Option<&'a Chunk>,
    pub planet: &'a Planet,
    pub particles_manager: &'a mut ParticlesManager,
    pub cubes_vec: &'a mut Vec<Aabb>,
}

#[derive(Default)]
pub struct EntityProperties {
    pub transform: InterporlatedTransform,
    pub aabb: Aabb,
    pub velocity: Vec3,

    pub light_level: u8,
    pub on_ground: bool,

    pub need_removed: bool,
}

impl EntityProperties {
    pub fn apply_gravity(&mut self) {
        const GRAVITY: f32 = 9.83 * 2.0;

        self.velocity.y -= GRAVITY * Game::FIXED_DT;
    }

    pub fn process_collision(&mut self, friction: f32, args: &mut EntityUpdateArgs) {
        self.velocity.x -= self.velocity.x * (friction * Game::FIXED_DT);
        if self.velocity.y > 0.0 { self.velocity.y -= self.velocity.y * (friction * Game::FIXED_DT) }
        self.velocity.z -= self.velocity.z * (friction * Game::FIXED_DT);


        if self.velocity.x.abs() < math::EPSILON { self.velocity.x = 0.0 }
        if self.velocity.y.abs() < math::EPSILON { self.velocity.y = 0.0 }
        if self.velocity.z.abs() < math::EPSILON { self.velocity.z = 0.0 }

        let mut velo = self.velocity * Game::FIXED_DT;
        let velo_org = velo;


        if let Some(chunk) = args.chunk {
            chunk.get_blocks_hitboxes(&self.aabb.expandv(velo), args.cubes_vec);
        }
        else {
            args.planet.get_blocks_hitboxes(&self.aabb.expandv(velo), args.cubes_vec);
        }

        self.aabb.response_collision(&mut velo, args.cubes_vec);

        self.on_ground = velo_org.y != velo.y && velo_org.y < 0.0;

        if velo_org.x != velo.x { self.velocity.x = 0.0 }
        if velo_org.y != velo.y { self.velocity.y = 0.0 }
        if velo_org.z != velo.z { self.velocity.z = 0.0 }
    }
}
