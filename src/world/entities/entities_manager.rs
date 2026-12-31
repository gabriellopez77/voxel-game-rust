use crate::{
    math::{self, Vec3i},
    render::{EntitiesRenderer, GlobalRenderer},
    resources::ResourcesManager,
    world::{
        Aabb,
        Chunk,
        ChunksManager,
        Planet,
        chunk::chunk_data::ChunkDataReadBehavior,
        entities::{
            EntityProperties, EntityUpdateArgs,
            ecs::{self, components::ItemModelRender},
        },
        light_engine::{self, LightType},
        particles::ParticlesManager,
    }
};

pub struct EntitiesManager {
    pub renderer: EntitiesRenderer,

    pub ecs_world: hecs::World,

    add_list: Vec<EntityProperties>,

    non_chunk_entities: Vec<EntityProperties>,

    cubes_vec: Vec<Aabb>,

    entities_count: i32,
}

impl EntitiesManager {
    pub fn new() -> Self {
        Self {
            renderer: EntitiesRenderer::new(),

            ecs_world: hecs::World::new(),

            add_list: Vec::new(),

            non_chunk_entities: Vec::new(),

            cubes_vec: Vec::new(),

            entities_count: 0,
        }
    }

    pub fn get_entities_count(&self) -> i32 { self.entities_count }

    pub fn start(&mut self, resources: &ResourcesManager, global_renderer: &GlobalRenderer) {
        self.renderer.start(resources, global_renderer);
    }

    pub fn tick(&mut self,
        resources: &mut ResourcesManager,
        planet: &mut Planet,
        particles_manager: &mut ParticlesManager
    ) {
        let chunks = planet.chunks_manager.get_ordered_chunks_list();

        while let Some(entity) = self.add_list.pop() {
            let chunk_pos = math::get_chunk_pos(entity.position);

            if let Some(chunk) = planet.chunks_manager.get_chunk(chunk_pos) {
                chunk.content.borrow_mut().entities.push(entity);
            }
            else {
                self.non_chunk_entities.push(entity);
            }
        }


        for chunk in chunks {
            let mut content = chunk.content.borrow_mut();

            for i in (0..content.entities.len()).rev() {
                if content.entities[i].need_removed {
                    let removed = content.entities.swap_remove(i);
                    let _ = self.ecs_world.despawn(removed.id);
                    self.entities_count -= 1;

                    continue;
                }

                let (last_chunk_pos, new_chunk_pos) = Self::tick_logic(
                    &mut self.ecs_world,
                    &mut content.entities[i],
                    Some(chunk),
                    planet,
                    particles_manager,
                    &mut self.cubes_vec
                );

                // the entity has changed of chunk
                if last_chunk_pos != new_chunk_pos {
                    let entity = content.entities.swap_remove(i);

                    if let Some(chunk) = planet.chunks_manager.get_chunk(new_chunk_pos) {
                        chunk.add_entity(entity);
                    }
                    else {
                        self.non_chunk_entities.push(entity);
                    }
                }
            }
        }

        for i in (0..self.non_chunk_entities.len()).rev() {
            if self.non_chunk_entities[i].need_removed {
                let removed = self.non_chunk_entities.swap_remove(i);
                let _ = self.ecs_world.despawn(removed.id);
                self.entities_count -= 1;

                continue;
            }

            let (last_chunk_pos, new_chunk_pos) = Self::tick_logic(
                &mut self.ecs_world,
                &mut self.non_chunk_entities[i],
                None,
                planet,
                particles_manager,
                &mut self.cubes_vec
            );

            // the entity has changed of chunk
            if last_chunk_pos != new_chunk_pos {
                if let Some(chunk) = planet.chunks_manager.get_chunk(new_chunk_pos) {
                    chunk.add_entity(self.non_chunk_entities.swap_remove(i));
                }
            }
        }
    }

    pub fn draw(&mut self,
        tick_alpha: f32,
        chunks_manager: &ChunksManager,
        global_renderer: &mut GlobalRenderer
    ) {
        let chunks = chunks_manager.get_ordered_chunks_list();

        let mut rendering_args = ecs::systems::RenderingSystemArgs {
            tick_alpha,

            entities_renderer: &mut self.renderer,
        };

        for chunk in chunks {
            let mut ch = chunk.content.borrow_mut();

            if !ch.inside_frustum { continue }

            ecs::systems::rendering_system(&mut self.ecs_world, &mut ch.entities, &mut rendering_args);
        }

        ecs::systems::rendering_system(&mut self.ecs_world, &mut self.non_chunk_entities, &mut rendering_args);

        self.renderer.draw(global_renderer);
    }

    pub fn add_entity(&mut self, entity: EntityProperties) {
        self.add_list.push(entity);
        self.entities_count += 1;
    }

    pub fn clear_entities(&mut self) {
        for i in 0..self.non_chunk_entities.len() {
            let _ = self.ecs_world.despawn(self.non_chunk_entities[i].id);
        }

        self.entities_count -= self.non_chunk_entities.len() as i32;

        self.non_chunk_entities.clear();
    }

    pub fn clear_entities_from_chunk(&mut self, entities: &mut Vec<EntityProperties>) {
        for i in 0..entities.len() {
            let _ = self.ecs_world.despawn(entities[i].id);
        }

        self.entities_count -= entities.len() as i32;

        entities.clear();
    }

    fn tick_logic(
        world: &mut hecs::World,
        entity: &mut EntityProperties,
        chunk: Option<&Chunk>,
        planet: &Planet,
        particles_manager: &mut ParticlesManager,
        cubes_vec: &mut Vec<Aabb>,
    ) -> (Vec3i, Vec3i) {
        let last_chunk_pos = math::get_chunk_pos(entity.position);

        if let Ok(item_model_render) = world.query_one_mut::<&mut ItemModelRender>(entity.id) {
            item_model_render.transform.new_frame();
        }


        ecs::components::ItemDrop::tick(world, entity);

        let mut physics_system_args = ecs::systems::PhysicsSystemArgs {
            planet,
            chunk,
            cubes_vec
        };

        ecs::systems::physics_system(world, entity, &mut physics_system_args);

        let global_pos = entity.position;
        let new_chunk_pos = math::get_chunk_pos(global_pos);

        if let Some(chunk) = chunk {
            let chunk_block = math::get_chunk_block(new_chunk_pos, global_pos);

            entity.light_level = chunk.data.get_light(chunk_block, LightType::Both);
        }
        else {
            entity.light_level = light_engine::MIN_LEVEL;
        }

        return (last_chunk_pos, new_chunk_pos);
    }
}
