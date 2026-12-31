use std::{collections::HashMap, sync::{Arc, Mutex}};
use parking_lot::RwLock;

use crate::{
    math::{self, Vec3i},
    render::ChunksRenderer,
    resources::{ThreadWorker, ThreadWorkerValue},
    utils::ObjectPool,
    world::{
        chunk::{
            Chunk,
            NeighborsChunksData,
            chunk_data::{ChunkData, ChunkDataFlags},
        },
        entities::EntitiesManager,
        light_engine,
        player::Camera,
        world_gen::WorldGen,
    }
};


pub struct ChunksManager {
    pub chunks: Arc<RwLock<HashMap<Vec3i, Option<Arc<Chunk>>>>>,
    world_gen: Arc<Mutex<WorldGen>>,

    render_distance: i32,
    pendings_chunks_count: i32,

    dispose_chunks_renderers_list: Vec<Arc<Chunk>>,
    remove_chunks_list: Vec<Vec3i>,
    add_chunks_list: Vec<(Vec3i, Option<Arc<Chunk>>)>,
    ordered_chunks: Vec<Arc<Chunk>>,

    last_player_chunk: Vec3i,
    update_change_chunk_logic: bool,
    need_ordering_chunks: bool,
    is_loading_stage: bool,

    pub chunks_gen_worker: ThreadWorkerValue<Arc<Chunk>, 4>,
    pub chunks_background_worker: ThreadWorker<1>,

    pub chunk_data_pool: ObjectPool<Arc<ChunkData>>,
}

impl ChunksManager {
    pub fn new() -> Self {
        Self {
            chunks: Arc::new(RwLock::new(HashMap::new())),
            world_gen: Arc::new(Mutex::new(WorldGen::new())),

            render_distance: 0,
            pendings_chunks_count: 0,

            dispose_chunks_renderers_list: Vec::new(),
            remove_chunks_list: Vec::new(),
            add_chunks_list: Vec::new(),
            ordered_chunks: Vec::new(),

            last_player_chunk: Vec3i::ZERO,
            update_change_chunk_logic: true,
            need_ordering_chunks: true,
            is_loading_stage: false,

            chunks_gen_worker: ThreadWorkerValue::new(),
            chunks_background_worker: ThreadWorker::new(),

            chunk_data_pool: ObjectPool::new(),
        }
    }

    pub fn get_pendings_chunks_count(&self) -> i32 { self.pendings_chunks_count }

    pub fn get_chunki(&self, x: i32, y: i32, z: i32) -> Option<Arc<Chunk>> {
        self.get_chunk(Vec3i::new(x, y, z))
    }

    pub fn get_chunk(&self, pos: Vec3i) -> Option<Arc<Chunk>> {
        if let Some(chunk) = self.chunks.read().get(&pos) {
            return chunk.clone();
        }

        return None;
    }

    pub fn get_load_chunks_factor(&self) -> f32 {
        if self.is_loading_stage {
            return self.chunks.read().len() as f32 / self.pendings_chunks_count as f32
        }

        return 1.0;
    }

    pub fn get_ordered_chunks_list(&self) -> &Vec<Arc<Chunk>> { &self.ordered_chunks }

    pub fn start(&mut self) {
        self.world_gen.lock().unwrap().start();

        self.chunks_gen_worker.start();
        self.chunks_background_worker.start();
    }

    pub fn cleanup(&mut self, chunks_renderer: &mut ChunksRenderer, entities_manager: &mut EntitiesManager) {
        for (pos, _) in &mut *self.chunks.write() {
            self.remove_chunks_list.push(*pos);
        }

        self.process_remove_chunks_list(entities_manager);
        self.dispose_chunks_renderers(chunks_renderer);


        self.chunks.write().clear();

        self.ordered_chunks.clear();

        self.chunk_data_pool.clear();

        self.chunks_gen_worker.clear();
        self.chunks_background_worker.clear();
    }

    pub fn stop(&mut self) {
        self.chunks_gen_worker.stop();
        self.chunks_background_worker.stop();
    }

    pub fn set_render_distance(&mut self, value: i32) {
        self.render_distance = value;
        self.update_change_chunk_logic = true;
    }

    pub fn tick(&mut self, player_chunk_pos: Vec3i, entities_manager: &mut EntitiesManager) {
        if self.last_player_chunk != player_chunk_pos || self.update_change_chunk_logic {
        //if self.update_change_chunk_logic {
            self.change_chunk_logic(player_chunk_pos, entities_manager);
        }

        self.process_chunks_gen();


        // sort chunks
        if self.need_ordering_chunks {
            self.need_ordering_chunks = false;

            self.ordered_chunks.sort_by(|ch1, ch2| {
                let ch1_distance = math::get_chunk_distance(ch1.position, player_chunk_pos);
                let ch2_distance = math::get_chunk_distance(ch2.position, player_chunk_pos);

                return ch1_distance.cmp(&ch2_distance);
            });
        }
    }

    pub fn draw_chunks(&self, dt: f32, camera: &Camera, chunks_renderer: &mut ChunksRenderer) {
        for ch in &self.ordered_chunks {
            ch.draw(camera, chunks_renderer, dt);
        }
    }

    pub fn dispose_chunks_renderers(&mut self, chunks_renderer: &mut ChunksRenderer) {
        for ch in &self.dispose_chunks_renderers_list {
            ch.content.borrow_mut().renderer.dispose(chunks_renderer);
        }

        self.dispose_chunks_renderers_list.clear();
    }

    pub fn load_chunks(&mut self, player_chunk_pos: Vec3i) {
        self.update_around_chunks(player_chunk_pos);

        self.is_loading_stage = true;
    }

    pub fn process_load_chunks(&mut self) {
        self.process_chunks_gen();

        self.is_loading_stage = !(self.chunks.read().len() == self.pendings_chunks_count as usize);
    }

    fn change_chunk_logic(&mut self, player_chunk_pos: Vec3i, entities_manager: &mut EntitiesManager) {
        self.ordered_chunks.clear();

        self.last_player_chunk = player_chunk_pos;
        self.update_change_chunk_logic = false;
        self.need_ordering_chunks = true;


        // add distant chunks to remove list
        for (pos, ch) in &*self.chunks.read() {
            let distance = math::get_chunk_distance(player_chunk_pos, *pos);

            if distance > self.render_distance {
                self.remove_chunks_list.push(*pos);
            }
            else if let Some(ch) = ch {
                self.ordered_chunks.push(ch.clone());
            }
        }

        self.process_remove_chunks_list(entities_manager);


        //let now = std::time::Instant::now();

        self.update_around_chunks(player_chunk_pos);

        self.process_add_chunks_list();
    }

    fn update_around_chunks(&mut self, player_chunk_pos: Vec3i) {
        let chunks = self.chunks.read();

        let start = player_chunk_pos - self.render_distance;
        let end = player_chunk_pos + self.render_distance;

        // create new chunks
        for x in start.x..=end.x {
        for z in start.z..=end.z {
            let new_chunk_pos = Vec3i::new(x, 0, z);

            let distance = math::get_chunk_distance(new_chunk_pos, player_chunk_pos);

            if distance > self.render_distance || chunks.contains_key(&new_chunk_pos) {
                continue
            }

            let world_gen = self.world_gen.clone();

            let new_chunk_data = self.chunk_data_pool.get_from_fn(|value| {
                if let Some(data) = Arc::get_mut(value) {
                    // resets chunk data to avoid corrupted values
                    *data = ChunkData::new(new_chunk_pos);

                    return true;
                }

                return false;
            });


            // create chunk async
            self.chunks_gen_worker.add_task(move || {
                let mut new_chunk = Chunk::new(new_chunk_pos, new_chunk_data);
                new_chunk.start(&mut world_gen.lock().unwrap());

                light_engine::compute_light_value(new_chunk.data.clone());

                return Arc::new(new_chunk);
            });

            self.pendings_chunks_count += 1;
            self.add_chunks_list.push((new_chunk_pos, None));
        }
        }
    }

    fn process_chunks_gen(&mut self) {
        self.chunks_gen_worker.process_tasks();

        while let Some(new_chunk) = self.chunks_gen_worker.get_finalized_task() {
            self.add_chunks_list.push((new_chunk.position, Some(new_chunk)));
        }

        self.process_add_chunks_list();
    }

    fn process_remove_chunks_list(&mut self, entities_manager: &mut EntitiesManager) {
        let mut chunks = self.chunks.write();

        for chunk_pos in &self.remove_chunks_list {
            let chunk = chunks.remove(chunk_pos).unwrap();

            if let Some(chunk) = chunk {
                chunk.remove_logic(entities_manager);

                self.chunk_data_pool.restore(chunk.data.clone());
                self.dispose_chunks_renderers_list.push(chunk.clone());
            }
        }

        self.remove_chunks_list.clear();
    }

    fn process_add_chunks_list(&mut self) {
        let mut chunks = self.chunks.write();

        while let Some((pos, chunk)) = self.add_chunks_list.pop() {
            if let Some(chunk) = chunk {
                self.need_ordering_chunks = true;
                self.ordered_chunks.push(chunk.clone());
                self.pendings_chunks_count -= 1;

                // maybe the chunk does not exits
                match chunks.get_mut(&pos) {
                    Some(ch) => *ch = Some(chunk.clone()),
                    None => continue
                };

                Chunk::update_neighbors(chunk.clone(), &chunks);

                // fix visual glitch
                let neighbors_data = NeighborsChunksData::new_from_neighrbors(&chunk.neighbors.read());
                self.regen_neighbor_chunks(&neighbors_data);

                let chunk_data = chunk.data.clone();
                let chunks_map = self.chunks.clone();

                // update light in chunks norders
                self.chunks_background_worker.add_task(move || {
                    light_engine::update_light_in_border_neighbors(chunks_map, chunk_data, neighbors_data);
                });
            }
            else {
                chunks.insert(pos, None);
            }
        }
    }

    fn regen_neighbor_chunks(&self, neighbors_data: &NeighborsChunksData) {
        if let Some(ref north) = neighbors_data.north { north.turn_on_flag(ChunkDataFlags::REGEN_MESH); }
        if let Some(ref south) = neighbors_data.south { south.turn_on_flag(ChunkDataFlags::REGEN_MESH); }
        if let Some(ref west) = neighbors_data.west { west.turn_on_flag(ChunkDataFlags::REGEN_MESH); }
        if let Some(ref east) = neighbors_data.east { east.turn_on_flag(ChunkDataFlags::REGEN_MESH); }
    }
}
