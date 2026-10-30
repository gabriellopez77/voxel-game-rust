use rand::RngExt;

use crate::{
    game::Game, math::{self, Vec2, Vec3}, world::{
        Chunk, blocks::{BlockIdState, block_registry},
        particles::{
            ParticlesBehavior,
            ParticlesBehaviorStartArgs,
            ParticlesInfo
        }
    }
};


pub struct BlockDestroyBehavior;

impl BlockDestroyBehavior {
    pub fn start(args: &mut ParticlesBehaviorStartArgs, id_state: BlockIdState, block_pos: Vec3) {
        let block_behaviors = block_registry::get().get(id_state);
        let world_tex_size = args.resources.world_texture.get_size();
        let particle_tex = block_behaviors.get_model(id_state.state).particle_coords.denormalized(world_tex_size);
        let tex_size = args.resources.world_texture.get_atlas_tex_size(block_behaviors.get_properties().internal_name);

        const SCALE: f32 = 4.0;

        //let now = std::time::Instant::now();
        for _ in 0..20 {
            let mut p = ParticlesInfo::default();
            p.life = rand::rng().random_range(math::ticks_from_seconds(0.4)..math::ticks_from_seconds(1.5));
            p.transform.set_scale(Vec3::from1(rand::rng().random_range(0.1..=0.2)));

            let uv_offsetx = rand::rng().random_range(0.0..=(tex_size.x - SCALE));
            let uv_offsety = rand::rng().random_range(0.0..=(tex_size.y - SCALE));

            p.uv.minx = particle_tex.minx + uv_offsetx;
            p.uv.miny = particle_tex.miny + uv_offsety;
            p.uv.maxx = p.uv.minx + SCALE;
            p.uv.maxy = p.uv.miny + SCALE;
            p.uv = p.uv.normalized(world_tex_size);

            let rand_pos = Vec3::new(
                rand::rng().random_range(0.0..=(1.0 - (p.transform.get_scale().x / 2.0))),
                rand::rng().random_range(0.0..=(1.0 - (p.transform.get_scale().y / 2.0))),
                rand::rng().random_range(0.0..=(1.0 - (p.transform.get_scale().z / 2.0))),
            );

            p.velocity = ((block_pos + rand_pos) - (block_pos + 0.5)).normalized() * 4.0;
            p.transform.set_position(block_pos + rand_pos);

            args.create_particle(p);
        }
    }
}

impl ParticlesBehavior for BlockDestroyBehavior {
    fn tick(&self, particle: &mut ParticlesInfo, chunk: Option<&Chunk>) {
        particle.update_velocity_x(ParticlesInfo::FRICTION);
        particle.add_gravity();
        particle.update_velocity_z(ParticlesInfo::FRICTION);

        particle.update_position();

        const MIN_LIFE: u32 = math::ticks_from_seconds(0.3);

        if particle.life < MIN_LIFE {
            particle.transform.set_scale(Vec3::lerp(
                Vec3::ZERO,
                particle.transform.get_scale(),
                particle.life as f32 / MIN_LIFE as f32)
            );
        }
    }
}
