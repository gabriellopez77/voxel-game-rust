use crate::{
    math::{self, Vec3},
    world::{
        Chunk,
        blocks::block_registry,
        items::ItemIdState,
        particles::{
            ParticlesBehavior,
            ParticlesBehaviorStartArgs,
            ParticlesInfo
        }
    }
};


pub struct BlockDestroyBehavior;

impl BlockDestroyBehavior {
    pub fn start(args: &mut ParticlesBehaviorStartArgs, id_state: ItemIdState, block_pos: Vec3) {
        let block_behaviors = block_registry::get().get(id_state);
        let particle_tex = block_behaviors.get_model(id_state.state).particle_coords.denormalized();
        let tex_size = particle_tex.get_size();

        const SCALE: f32 = 4.0;

        //let now = std::time::Instant::now();
        for _ in 0..20 {
            let mut p = ParticlesInfo::new();
            p.life = fastrand::u32(math::ticks_from_seconds(0.4)..=math::ticks_from_seconds(1.5));
            p.transform.set_scale(Vec3::from1(math::rand_range_f32(0.1, 0.2)));

            let uv_offsetx = math::rand_range_f32(0.0, (tex_size.x - SCALE).abs());
            let uv_offsety = math::rand_range_f32(0.0, (tex_size.y - SCALE).abs());

            p.coords = particle_tex.clone();
            p.coords.minx = particle_tex.minx + uv_offsetx;
            p.coords.miny = particle_tex.miny + uv_offsety;
            p.coords.maxx = p.coords.minx + SCALE;
            p.coords.maxy = p.coords.miny + SCALE;
            p.coords = p.coords.normalized();

            let rand_pos = Vec3::new(
                math::rand_range_f32(0.0, 1.0 - (p.transform.get_scale().x / 2.0)),
                math::rand_range_f32(0.0, 1.0 - (p.transform.get_scale().y / 2.0)),
                math::rand_range_f32(0.0, 1.0 - (p.transform.get_scale().z / 2.0)),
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
