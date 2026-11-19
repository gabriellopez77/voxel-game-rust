use crate::{
    math::{self, Vec3i},
    render::{EntitiesRenderer, GlobalRenderer},
    resources::ResourcesManager,
    world::{
        Chunk, ChunksManager, Planet, Aabb,
        chunk::chunk_data::ChunkDataReadBehavior,
        entities::{EntityBase, EntityUpdateArgs},
        light_engine::{self, LightType},
        particles::ParticlesManager
    }
};


pub struct EntitiesManager {
    pub renderer: EntitiesRenderer,

    add_queue: Vec<Box<dyn EntityBase>>,

    non_chunk_entities: Vec<Box<dyn EntityBase>>,

    cubes_vec: Vec<Aabb>,

    entities_count: i32,
}

impl EntitiesManager {
    pub fn new() -> Self {
        Self {
            renderer: EntitiesRenderer::new(),

            add_queue: Vec::new(),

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
        tick: u32,
        resources: &mut ResourcesManager,
        planet: &mut Planet,
        particles_manager: &mut ParticlesManager
    ) {
        let chunks = planet.chunks_manager.get_ordered_chunks_list();

        while let Some(mut entity) = self.add_queue.pop() {
            let chunk_pos = math::get_chunk_pos(entity.get_properties().aabb.get_min());
            entity.start(resources);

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
                if content.entities[i].get_properties().need_removed {
                    content.entities.swap_remove(i);
                    self.entities_count -= 1;

                    continue;
                }

                let (last_chunk_pos, new_chunk_pos) = Self::tick_logic(
                    &mut content.entities[i],
                    tick,
                    Some(chunk),
                    planet,
                    particles_manager,
                    &mut self.cubes_vec
                );

                // the entity has changed of chunk
                if last_chunk_pos != new_chunk_pos {
                    if let Some(chunk) = planet.chunks_manager.get_chunk(new_chunk_pos) {
                        chunk.content.borrow_mut().entities.push(content.entities.swap_remove(i));
                    }
                    else {
                        self.non_chunk_entities.push(content.entities.swap_remove(i));
                    }
                }
            }
        }

        for i in (0..self.non_chunk_entities.len()).rev() {
            if self.non_chunk_entities[i].get_properties().need_removed {
                self.non_chunk_entities.swap_remove(i);
                self.entities_count -= 1;

                continue;
            }

            let (last_chunk_pos, new_chunk_pos) = Self::tick_logic(
                &mut self.non_chunk_entities[i],
                tick,
                None,
                planet,
                particles_manager,
                &mut self.cubes_vec
            );

            // the entity has changed of chunk
            if last_chunk_pos != new_chunk_pos {
                if let Some(chunk) = planet.chunks_manager.get_chunk(new_chunk_pos) {
                    chunk.content.borrow_mut().entities.push(self.non_chunk_entities.swap_remove(i));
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

        for chunk in chunks {
            let mut ch = chunk.content.borrow_mut();

            if !ch.inside_frustum { continue }

            for entity in &mut ch.entities {
                entity.draw(tick_alpha, &mut self.renderer, global_renderer);
            }
        }

        for entity in &mut self.non_chunk_entities {
            entity.draw(tick_alpha, &mut self.renderer, global_renderer);
        }

        self.renderer.draw(global_renderer);
    }

    pub fn add_entity<T>(&mut self, entity: T)
    where
        T: EntityBase, for<'a> T: 'a
    {
        self.add_queue.push(Box::new(entity));
        self.entities_count += 1;
    }

    pub fn clear_entities(&mut self) {
        self.entities_count -= self.non_chunk_entities.len() as i32;

        self.non_chunk_entities.clear();
    }

    pub fn clear_entities_from_chunk(&mut self, entities: &mut Vec<Box<dyn EntityBase>>) {
        self.entities_count -= entities.len() as i32;

        entities.clear();
    }

    fn tick_logic(
        entity: &mut Box<dyn EntityBase>,
        tick: u32,
        chunk: Option<&Chunk>,
        planet: &Planet,
        particles_manager: &mut ParticlesManager,
        cubes_vec: &mut Vec<Aabb>,
    ) -> (Vec3i, Vec3i) {
        let last_chunk_pos = math::get_chunk_pos(entity.get_properties().aabb.get_min());

        let mut args = EntityUpdateArgs {
            tick,
            chunk: chunk.clone(),
            planet,
            particles_manager,
            cubes_vec,
        };

        entity.get_properties().transform.new_frame();
        entity.tick(&mut args);

        let global_pos = entity.get_properties().aabb.get_min();
        let new_chunk_pos = math::get_chunk_pos(global_pos);

        if let Some(chunk) = chunk {
            let chunk_block = math::get_chunk_block(new_chunk_pos, global_pos);

            entity.get_properties().light_level = chunk.data.get_light(chunk_block, LightType::Both);
        }
        else {
            entity.get_properties().light_level = light_engine::MIN_LEVEL;
        }

        return (last_chunk_pos, new_chunk_pos);
    }
}
