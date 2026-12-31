use crate::{
    game::Game,
    math::{self, Matrix4},
    render::{EntitiesRenderer, GlobalRenderer},
    world::{
        Aabb,
        Chunk,
        Planet,
        entities::{
            EntityProperties,
            ecs::components,
        }
    }
};


pub struct PhysicsSystemArgs<'a> {
    pub planet: &'a Planet,
    pub chunk: Option<&'a Chunk>,
    pub cubes_vec: &'a mut Vec<Aabb>
}

pub struct RenderingSystemArgs<'a> {
    pub tick_alpha: f32,

    pub entities_renderer: &'a mut EntitiesRenderer,
    //pub global_renderer: &'a mut GlobalRenderer,
}

pub fn physics_system(world: &mut hecs::World, entity: &mut EntityProperties, args: &mut PhysicsSystemArgs) {
    if let Ok(phy_comp) = world.query_one_mut::<&mut components::Physics>(entity.id) {
        phy_comp.velocity.y -= phy_comp.gravity_multiplier;

        phy_comp.velocity.x -= phy_comp.velocity.x * phy_comp.friction;
        if phy_comp.velocity.y > 0.0 { phy_comp.velocity.y -= phy_comp.velocity.y * phy_comp.friction }
        phy_comp.velocity.z -= phy_comp.velocity.z * phy_comp.friction;

        if phy_comp.velocity.x.abs() < math::EPSILON { phy_comp.velocity.x = 0.0 }
        if phy_comp.velocity.y.abs() < math::EPSILON { phy_comp.velocity.y = 0.0 }
        if phy_comp.velocity.z.abs() < math::EPSILON { phy_comp.velocity.z = 0.0 }


        let mut velo = phy_comp.velocity * Game::FIXED_DT;
        let velo_org = velo;

        let mut aabb = phy_comp.aabb.clone_movev(entity.position + phy_comp.aabb_offset);

        if let Some(chunk) = args.chunk {
            chunk.get_blocks_hitboxes(&aabb.expandv(velo), args.cubes_vec);
        }
        else {
            args.planet.get_blocks_hitboxes(&aabb.expandv(velo), args.cubes_vec);
        }

        aabb.response_collision(&mut velo, args.cubes_vec);

        phy_comp.on_ground = velo_org.y != velo.y && velo_org.y < 0.0;

        if velo_org.x != velo.x { phy_comp.velocity.x = 0.0 }
        if velo_org.y != velo.y { phy_comp.velocity.y = 0.0 }
        if velo_org.z != velo.z { phy_comp.velocity.z = 0.0 }

        entity.position = aabb.get_min() - phy_comp.aabb_offset;
    }
}

pub fn rendering_system(world: &mut hecs::World, entities: &mut [EntityProperties], args: &mut RenderingSystemArgs) {
    for entity in entities {
        if let Ok(render) = world.query_one_mut::<&mut components::ItemModelRender>(entity.id) {
            let matrix = render.transform.get_transform(args.tick_alpha).to_matrix_origin_center();

            args.entities_renderer.add_item_model(matrix, entity.light_level, render.mesh.clone());

            if render.count >= 2 {
                let mut offset = Matrix4::IDENTITY;
                offset.translate(0.13, 0.07, 0.1);
                args.entities_renderer.add_item_model(matrix * offset, entity.light_level, render.mesh.clone());
            }
            if render.count >= 16 {
                let mut offset = Matrix4::IDENTITY;
                offset.translate(0.05, 0.13, 0.2);
                args.entities_renderer.add_item_model(matrix * offset, entity.light_level, render.mesh.clone());
            }
            if render.count >= 32 {
                let mut offset = Matrix4::IDENTITY;
                offset.translate(-0.1, 0.08, 0.3);
                args.entities_renderer.add_item_model(matrix * offset, entity.light_level, render.mesh.clone());
            }
            if render.count >= 48 {
                let mut offset = Matrix4::IDENTITY;
                offset.translate(0.1, -0.05, 0.4);
                args.entities_renderer.add_item_model(matrix * offset, entity.light_level, render.mesh.clone());
            }
        }
    }
}
