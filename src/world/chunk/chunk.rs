use std::{cell::RefCell, collections::HashMap};
use std::sync::Arc;
use parking_lot::RwLock;

use crate::world::entities::EntityProperties;
use crate::{
   game::Directions,
   math::{self, Vec3, Vec3i},
   render::{
       ChunkMesh,
       ChunksRenderer,
       chunks_renderer::ChunkMeshResult,
       vertices_data::{BlockItemVertices, ChunkVertices},
   },
   world::{
       Aabb,
       blocks::{block_behaviors::BlockBehaviorsState, block_registry},
       chunk::{
           NeighborsChunksGetter,
           chunk_data::{
               ChunkData,
               ChunkDataFlags,
               ChunkDataReadBehavior,
               ChunkDataReadGuard,
           },
           neighbors_chunks_data_getter::NeighborsChunksData,
       },
       entities::EntitiesManager,
       light_engine::LightType, player::Camera, world_gen::WorldGen,
   }
};


pub struct SingleThreadContent {
    pub renderer: ChunkMesh,
    pub inside_frustum: bool,

    pub entities: Vec<EntityProperties>,
}

pub struct Chunk {
    pub position: Vec3i,
    pub visual_position: Vec3,

    pub data: Arc<ChunkData>,
    pub neighbors: RwLock<NeighborsChunksGetter>,

    pub content: RefCell<SingleThreadContent>,
}

// SAFETY: 'content' is acessed only on the main thread
unsafe impl Sync for Chunk {}
unsafe impl Send for Chunk {}

impl Chunk {
    pub const CHUNK_SIZE: Vec3i = Vec3i { x: 16, y: 128, z: 16 };
    pub const CHUNK_SIZE_MINUS_ONE: Vec3i = Vec3i { x: 15, y: 127, z: 15 };
    pub const CHUNK_SIZEF: Vec3 = Vec3 { x: 16.0, y: 128.0, z: 16.0 };
    pub const SUB_CHUNK_SIZE: Vec3i = Vec3i { x: 16, y: 16, z: 16 };
    pub const CHUNK_DATA_SIZE: usize = (Self::CHUNK_SIZE.x * Self::CHUNK_SIZE.y * Self::CHUNK_SIZE.z) as usize;
    pub const SUB_CHUNK_DATA_SIZE: usize = (Self::SUB_CHUNK_SIZE.x * Self::SUB_CHUNK_SIZE.y * Self::SUB_CHUNK_SIZE.z) as usize;
    pub const SUB_CHUNK_COUNT: usize = (Self::CHUNK_SIZE.y / Self::SUB_CHUNK_SIZE.y) as usize;
    pub const REGION_SIZE: usize = 16;

    pub fn new(position: Vec3i, chunk_data: Option<Arc<ChunkData>>) -> Self {
        let visual_position = position * Self::CHUNK_SIZE;

        Self {
            position,
            visual_position: visual_position.as_vec3(),

            data: if let Some(data) = chunk_data { data } else { Arc::new(ChunkData::new(position)) },

            neighbors: RwLock::new(NeighborsChunksGetter::EMPTY),

            content: RefCell::new(SingleThreadContent {
                renderer: ChunkMesh::new(),
                inside_frustum: false,

                entities: Vec::new(),
            }),
        }
    }

    pub fn start(&mut self, world_gen: &mut WorldGen) {
        world_gen.gen_data(self.position, &self.data);
    }

    pub fn draw(&self,
        camera: &Camera,
        renderer: &mut ChunksRenderer,
        dt: f32,
    ) {
        let mut content = self.content.borrow_mut();

        if camera.view_changed {
            content.inside_frustum = camera.chunk_inside_frustum(self.visual_position);
        }

        if !content.inside_frustum { return }

        if self.data.need_regen_mesh() {
            self.data.turn_off_flag(ChunkDataFlags::REGEN_MESH);

            renderer.gen_mesh(&self.neighbors.read(), self.data.clone(), self.position);
        }

        content.renderer.draw(dt, renderer);
    }

    pub fn add_entity(&self, entity: EntityProperties) {
        self.content.borrow_mut().entities.push(entity);
    }

    pub fn update_neighbors(chunk: Arc<Chunk>, chunks: &HashMap<Vec3i, Option<Arc<Chunk>>>) {
        let neighbors = NeighborsChunksGetter::new(chunks, chunk.position, true);

        if let Some(ref north) = neighbors.north { north.neighbors.write().south = Some(chunk.clone()) }
        if let Some(ref south) = neighbors.south { south.neighbors.write().north = Some(chunk.clone()) }
        if let Some(ref west) = neighbors.west { west.neighbors.write().east = Some(chunk.clone()) }
        if let Some(ref east) = neighbors.east { east.neighbors.write().west = Some(chunk.clone()) }
        if let Some(ref southwest) = neighbors.southwest { southwest.neighbors.write().northeast = Some(chunk.clone()) }
        if let Some(ref southeast) = neighbors.southeast { southeast.neighbors.write().northwest = Some(chunk.clone()) }
        if let Some(ref northwest) = neighbors.northwest { northwest.neighbors.write().southeast = Some(chunk.clone()) }
        if let Some(ref northeast) = neighbors.northeast { northeast.neighbors.write().southwest = Some(chunk.clone()) }

        *chunk.neighbors.write() = neighbors;
    }

    pub fn remove_logic(&self, entities_manager: &mut EntitiesManager) {
        entities_manager.clear_entities_from_chunk(&mut self.content.borrow_mut().entities);

        let neighbors = self.neighbors.write();

        if let Some(ref north) = neighbors.north { north.neighbors.write().south = None }
        if let Some(ref south) = neighbors.south { south.neighbors.write().north = None }
        if let Some(ref west) = neighbors.west { west.neighbors.write().east = None }
        if let Some(ref east) = neighbors.east { east.neighbors.write().west = None }
        if let Some(ref southwest) = neighbors.southwest { southwest.neighbors.write().northeast = None }
        if let Some(ref southeast) = neighbors.southeast { southeast.neighbors.write().northwest = None }
        if let Some(ref northwest) = neighbors.northwest { northwest.neighbors.write().southeast = None }
        if let Some(ref northeast) = neighbors.northeast { northeast.neighbors.write().southwest = None }
    }

    pub fn get_blocks_hitboxes(&self, cube: &Aabb, cubes_vec: &mut Vec<Aabb>) {
        let x = cube.x0.floor() as i32;
        let y = cube.y0.floor() as i32;
        let z = cube.z0.floor() as i32;
        let xmax = cube.x1.ceil() as i32;
        let ymax = cube.y1.ceil() as i32;
        let zmax = cube.z1.ceil() as i32;

        cubes_vec.clear();

        self.get_blocks_hitboxes_recursive(x, y, z, xmax, ymax, zmax, cubes_vec);
    }

    fn get_blocks_hitboxes_recursive(&self, x: i32, y: i32, z: i32, xmax: i32, ymax: i32, zmax: i32, cubes: &mut Vec<Aabb>) {
        for x in x..xmax {
        for y in y..ymax {
        for z in z..zmax {
            let global_coords = Vec3i::new(x, y, z).as_vec3();
            let chunk_pos = math::get_chunk_pos(global_coords);

            if chunk_pos != self.position {
                if let Some(neighbor) = self.get_neighbor_chunk(chunk_pos) {
                    neighbor.get_blocks_hitboxes_recursive(x, y, z, xmax, ymax, zmax, cubes);
                }
            }
            else {
                let chunk_block = math::get_chunk_block(chunk_pos, global_coords);

                let id_state = self.data.get_block_id_state(chunk_block);

                if let Some(collision_box) = &block_registry::get().get(id_state).get_collision_box(id_state.state) {
                    cubes.push(collision_box.clone_move(x as f32, y as f32, z as f32));
                }
            }
        }
        }
        }
    }

    //pub fn process_entity_collision(&self) {
    //    let process_collisions = |entity: &mut dyn EntityBase, chunk: &Chunk| {
    //        if chunk.content.borrow().entities.is_empty() { return }

    //        let chunk_aabb = Aabb::new(
    //            chunk.visual_position.x,
    //            chunk.visual_position.y,
    //            chunk.visual_position.z,

    //            chunk.visual_position.x + Self::CHUNK_SIZEF.x,
    //            chunk.visual_position.y + Self::CHUNK_SIZEF.y,
    //            chunk.visual_position.z + Self::CHUNK_SIZEF.z
    //        );


    //        if !chunk_aabb.intersects(&entity.get_collision_aabb()) { return }

    //        for ch_entity in &chunk.content.borrow().entities {
    //            if ch_entity.borrow().get_collision_aabb().intersects(&entity.get_collision_aabb()) {
    //                entity.on_collider(&ch_entity);
    //            }
    //        }
    //    };

    //    let content_borrow = self.content.borrow();

    //    if content_borrow.entities.is_empty() {
    //        return
    //    }

    //    let neighbors = self.neighbors.read();

    //    //let mut tt = 0;
    //    for i1 in 0..content_borrow.entities.len() {
    //        let mut entity_borrow = content_borrow.entities[i1].borrow_mut();

    //        for i2 in (i1 + 1)..content_borrow.entities.len() {
    //            // are the same entity
    //            //if i1 == i2 {
    //            //    continue;
    //            //}

    //            //tt += 1;
    //            if !entity_borrow.get_collision_aabb().intersects(&content_borrow.entities[i2].borrow().get_collision_aabb()) {
    //                continue;
    //            }

    //            entity_borrow.on_collider(&content_borrow.entities[i2]);
    //        }

    //        if let Some(ch) = &neighbors.north { process_collisions(&mut *entity_borrow, &ch) }
    //        if let Some(ch) = &neighbors.south { process_collisions(&mut *entity_borrow, &ch) }
    //        if let Some(ch) = &neighbors.west { process_collisions(&mut *entity_borrow, &ch) }
    //        if let Some(ch) = &neighbors.east { process_collisions(&mut *entity_borrow, &ch) }
    //        if let Some(ch) = &neighbors.southwest { process_collisions(&mut *entity_borrow, &ch) }
    //        if let Some(ch) = &neighbors.southeast { process_collisions(&mut *entity_borrow, &ch) }
    //        if let Some(ch) = &neighbors.northwest { process_collisions(&mut *entity_borrow, &ch) }
    //        if let Some(ch) = &neighbors.northeast { process_collisions(&mut *entity_borrow, &ch) }
    //    }

    //    //println!("iteratios: {tt}");
    //}


    fn get_neighbor_chunk(&self, chunk_pos: Vec3i) -> Option<Arc<Chunk>> {
        let pos = self.position;

        if chunk_pos == Vec3i::new(pos.x, pos.y, pos.z + 1) { return self.neighbors.read().south.clone(); }
        if chunk_pos == Vec3i::new(pos.x, pos.y, pos.z - 1) { return self.neighbors.read().north.clone(); }
        if chunk_pos == Vec3i::new(pos.x - 1, pos.y, pos.z) { return self.neighbors.read().west.clone(); }
        if chunk_pos == Vec3i::new(pos.x + 1, pos.y, pos.z) { return self.neighbors.read().east.clone(); }
        if chunk_pos == Vec3i::new(pos.x - 1, pos.y, pos.z + 1) { return self.neighbors.read().southwest.clone(); }
        if chunk_pos == Vec3i::new(pos.x + 1, pos.y, pos.z + 1) { return self.neighbors.read().southeast.clone(); }
        if chunk_pos == Vec3i::new(pos.x - 1, pos.y, pos.z - 1) { return self.neighbors.read().northwest.clone(); }
        if chunk_pos == Vec3i::new(pos.x + 1, pos.y, pos.z - 1) { return self.neighbors.read().northeast.clone(); }

        return None;
    }

    pub fn gen_mesh(chunk_data: Arc<ChunkData>, neighbors_data: NeighborsChunksData, mesh_result: &mut ChunkMeshResult) {
        let guard = chunk_data.read_guard();

        let chunk_pos = guard.get_position().as_vec3() * Self::CHUNK_SIZEF;
        let blocks_manager = block_registry::get();

        for x in 0..Chunk::CHUNK_SIZE.x {
        for y in 0..Chunk::CHUNK_SIZE.y {
        for z in 0..Chunk::CHUNK_SIZE.z {
            let id_state = guard.get_block_id_state(Vec3i::new(x, y, z));

            // air does not have model
            if id_state.id == 0 { continue }

            let behaviors_state = BlockBehaviorsState(blocks_manager.get(id_state), id_state.state);
            let properties = behaviors_state.0.get_properties();
            let mesh = &behaviors_state.0.get_model(id_state.state);

            let chunk_block = Vec3::new(x as f32, y as f32, z as f32);
            let vertices = mesh_result.get_vertices(properties.renderer_type);
            let mut draw = false;

            // add nothing faces
            Self::add_face(&guard, &neighbors_data, vertices, &mesh.nothing_vertices, chunk_block, chunk_pos, None, behaviors_state);


            // up
            if y < Chunk::CHUNK_SIZE_MINUS_ONE.y {
                let around = guard.get_block_behaviors_state(Vec3i::new(x, y + 1, z));
                draw = Self::draw_face(behaviors_state, around, Directions::Up);
            }
            else if y == Chunk::CHUNK_SIZE_MINUS_ONE.y { draw = true }

            if draw { Self::add_face(&guard, &neighbors_data, vertices, &mesh.up_vertices, chunk_block, chunk_pos, Some(Directions::Up), behaviors_state); }
            draw = false;


            // down
            if y > 0 {
                let around = guard.get_block_behaviors_state(Vec3i::new(x, y - 1, z));
                draw = Self::draw_face(behaviors_state, around, Directions::Down);
            }

            if draw { Self::add_face(&guard, &neighbors_data, vertices, &mesh.down_vertices, chunk_block, chunk_pos, Some(Directions::Down), behaviors_state) }
            draw = false;


            // south
            if z < Chunk::CHUNK_SIZE_MINUS_ONE.z {
                let around = guard.get_block_behaviors_state(Vec3i::new(x, y, z + 1));
                draw = Self::draw_face(behaviors_state, around, Directions::South);
            }
            else if let Some(ref south) = neighbors_data.south {
                let around = south.get_block_behaviors_state(Vec3i::new(x, y, 0));
                draw = Self::draw_face(behaviors_state, around, Directions::South);
            }

            if draw { Self::add_face(&guard, &neighbors_data, vertices, &mesh.south_vertices, chunk_block, chunk_pos, Some(Directions::South), behaviors_state) }
            draw = false;


            // north
            if z > 0 {
                let around = guard.get_block_behaviors_state(Vec3i::new(x, y, z - 1));
                draw = Self::draw_face(behaviors_state, around, Directions::North);
            }
            else if let Some(ref north) = neighbors_data.north {
                let around = north.get_block_behaviors_state(Vec3i::new(x, y, Self::CHUNK_SIZE_MINUS_ONE.z));
                draw = Self::draw_face(behaviors_state, around, Directions::North);
            }

            if draw { Self::add_face(&guard, &neighbors_data, vertices, &mesh.north_vertices, chunk_block, chunk_pos, Some(Directions::North), behaviors_state) }
            draw = false;


            // east
            if x < Chunk::CHUNK_SIZE_MINUS_ONE.x {
                let around = guard.get_block_behaviors_state(Vec3i::new(x + 1, y, z));
                draw = Self::draw_face(behaviors_state, around, Directions::East);
            }
            else if let Some(ref east) = neighbors_data.east {
                let around = east.get_block_behaviors_state(Vec3i::new(0, y, z));
                draw = Self::draw_face(behaviors_state, around, Directions::East);
            }

            if draw { Self::add_face(&guard, &neighbors_data, vertices, &mesh.east_vertices, chunk_block, chunk_pos, Some(Directions::East), behaviors_state) }
            draw = false;


            // west
            if x > 0 {
                let around = guard.get_block_behaviors_state(Vec3i::new(x - 1, y, z));
                draw = Self::draw_face(behaviors_state, around, Directions::West);
            }
            else if let Some(ref west) = neighbors_data.west {
                let around = west.get_block_behaviors_state(Vec3i::new(Self::CHUNK_SIZE_MINUS_ONE.x, y, z));
                draw = Self::draw_face(behaviors_state, around, Directions::West);
            }

            if draw { Self::add_face(&guard, &neighbors_data, vertices, &mesh.west_vertices, chunk_block, chunk_pos, Some(Directions::West), behaviors_state) }
        }
        }
        }
    }

    fn add_face(
        chunk_data: &ChunkDataReadGuard,
        neighbors_data: &NeighborsChunksData,
        vertices: &mut Vec<ChunkVertices>,
        mesh_vertices: &Vec<BlockItemVertices>,
        chunk_block: Vec3,
        chunk_pos: Vec3,
        dir: Option<Directions>,
        behaviors_state: BlockBehaviorsState
    ) {
        let ambient_occlusion = behaviors_state.0.affected_by_ambient_occlusion();

        for i in (0..mesh_vertices.len()).step_by(4) {
            let vert1 = &mesh_vertices[i + 0];
            let vert2 = &mesh_vertices[i + 1];
            let vert3 = &mesh_vertices[i + 2];
            let vert4 = &mesh_vertices[i + 3];

            let mut ao1: u8 = 3;
			let mut ao2: u8 = 3;
			let mut ao3: u8 = 3;
			let mut ao4: u8 = 3;

			let chunk_blocki = chunk_block.as_vec3i();

			let light_level = Self::get_light_level(chunk_data, neighbors_data, chunk_blocki, vert1.vertices, dir);
			let light_level = behaviors_state.0.compute_light_levels(light_level);

			if let Some(dir) = dir && ambient_occlusion {
                ao1 = Self::get_ao_level(chunk_data, neighbors_data, chunk_blocki, vert1.vertices, dir, 1);
                ao2 = Self::get_ao_level(chunk_data, neighbors_data, chunk_blocki, vert2.vertices, dir, 2);
                ao3 = Self::get_ao_level(chunk_data, neighbors_data, chunk_blocki, vert3.vertices, dir, 3);
                ao4 = Self::get_ao_level(chunk_data, neighbors_data, chunk_blocki, vert4.vertices, dir, 4);
			}

			// it do not change per face, not vertex
			let shade = behaviors_state.0.compute_face_shade(vert1.shade);

            let flag1 = ao1 | ((shade as u8) << 2);
            let flag2 = ao2 | ((shade as u8) << 2);
            let flag3 = ao3 | ((shade as u8) << 2);
            let flag4 = ao4 | ((shade as u8) << 2);

            vertices.push(ChunkVertices { vertices: vert1.vertices + chunk_block + chunk_pos, normal: vert1.normal, uv: vert1.uv, light: light_level, flags: flag1 });
            vertices.push(ChunkVertices { vertices: vert2.vertices + chunk_block + chunk_pos, normal: vert2.normal, uv: vert2.uv, light: light_level, flags: flag2 });
            vertices.push(ChunkVertices { vertices: vert3.vertices + chunk_block + chunk_pos, normal: vert3.normal, uv: vert3.uv, light: light_level, flags: flag3 });
            vertices.push(ChunkVertices { vertices: vert4.vertices + chunk_block + chunk_pos, normal: vert4.normal, uv: vert4.uv, light: light_level, flags: flag4 });
        }
    }

    fn draw_face(current: BlockBehaviorsState, other: BlockBehaviorsState, dir: Directions) -> bool {
        let current_prop = current.0.get_properties();
        let other_prop = other.0.get_properties();

        // both blocks is opaque, then current face should not be rendered
        if current.0.is_opaque() && other.0.is_opaque() {
            return false;
        }

	    if !other.0.is_opaque() {
      		if *current_prop == *other_prop {
      		    return current.0.should_render_face_twin(current.1, dir, other);
      		}
	    }

		return current.0.should_render_face(dir, other.0);
    }

    fn get_light_level(
        chunk_data: &ChunkDataReadGuard,
        neighbors_data: &NeighborsChunksData,
        ch_block: Vec3i,
        face_pos: Vec3,
        dir: Option<Directions>,
    ) -> u8 {
        let get_light = |dx: f32, dy: f32, dz: f32| -> u8 {
            let ndx = (if dx < 0.0 { dx.ceil() } else { dx.floor() }).clamp(-1.0, 1.0) as i32;
            let ndy = (if dy < 0.0 { dy.ceil() } else { dy.floor() }).clamp(-1.0, 1.0) as i32;
            let ndz = (if dz < 0.0 { dz.ceil() } else { dz.floor() }).clamp(-1.0, 1.0) as i32;

            let chunk_pos = chunk_data.get_position();

            let global_block = (chunk_pos * Self::CHUNK_SIZE) + ch_block + Vec3i::new(ndx, ndy, ndz);

      		if global_block.y > Self::CHUNK_SIZE_MINUS_ONE.y || global_block.y < 0 {
			    return 0;
            }

            let other_chunk_pos = math::get_chunk_pos(global_block.as_vec3());
		    let other_chunk_block = math::get_chunk_block(other_chunk_pos, global_block.as_vec3());

		    if other_chunk_pos != chunk_pos {
			    let ch = {
    				if other_chunk_pos == Vec3i::new(chunk_pos.x, 0, chunk_pos.z - 1) { neighbors_data.north.as_ref() }
    			    else if other_chunk_pos == Vec3i::new(chunk_pos.x, 0, chunk_pos.z + 1) { neighbors_data.south.as_ref() }
    			    else if other_chunk_pos == Vec3i::new(chunk_pos.x - 1, 0, chunk_pos.z) { neighbors_data.west.as_ref() }
    			    else { neighbors_data.east.as_ref() }
				};

				if let Some(ch) = ch {
				    return ch.get_light(other_chunk_block, LightType::Both);
				}
		    }

			return chunk_data.get_light(other_chunk_block, LightType::Both);
        };


        if let Some(dir) = dir {
            return match dir {
                Directions::Up => get_light(0.0, face_pos.y, 0.0),
                Directions::Down => get_light(0.0, -1.0 + face_pos.y, 0.0),
                Directions::South => get_light(0.0, 0.0, face_pos.z),
                Directions::North => get_light(0.0, 0.0, -1.0 + face_pos.z),
                Directions::West => get_light(-1.0 + face_pos.x, 0.0, 0.0),
                Directions::East => get_light(face_pos.x, 0.0, 0.0),
            };
        }

		return chunk_data.get_light(ch_block, LightType::Both);
    }

    fn get_ao_level(
        chunk_data: &ChunkDataReadGuard,
        neighbors_data: &NeighborsChunksData,
        ch_block: Vec3i,
        face_pos: Vec3,
        dir: Directions,
        vertex: u8
    ) -> u8 {
        let ch_pos = { chunk_data.get_position() };

   	    let get_ao = |dx: f32, dy: f32, dz: f32| -> u8 {
            let ndx = (if dx < 0.0 { dx.ceil() } else { dx.floor() }).clamp(-1.0, 1.0) as i32;
            let ndy = (if dy < 0.0 { dy.ceil() } else { dy.floor() }).clamp(-1.0, 1.0) as i32;
            let ndz = (if dz < 0.0 { dz.ceil() } else { dz.floor() }).clamp(-1.0, 1.0) as i32;

      		// block in same chunk
		    if ch_block.x >= 1 && ch_block.x <= 14 && ch_block.z >= 1 && ch_block.z <= 14 {
			    let new_ch_block = ch_block + Vec3i::new(ndx, ndy, ndz);

			    if new_ch_block.y > Self::CHUNK_SIZE_MINUS_ONE.y || new_ch_block.y < 0 {
				    return 0;
				}

			    return chunk_data.get_block_behaviors(new_ch_block).causes_ambient_occlusion() as u8;
		    }


		    // in another chunk
		    let global_block = (ch_pos * Self::CHUNK_SIZE) + ch_block + Vec3i::new(ndx, ndy, ndz);

		    if global_block.y > Self::CHUNK_SIZE_MINUS_ONE.y || global_block.y < 0 {
			    return 0;
			}

		    let other_ch_pos = math::get_chunk_pos(global_block.as_vec3());
		    let other_chunk_block = math::get_chunk_block(other_ch_pos, global_block.as_vec3());

    		if other_ch_pos != ch_pos {
                let ch = {
                    if      other_ch_pos == Vec3i::new(ch_pos.x, 0, ch_pos.z - 1) { neighbors_data.north.as_ref() }
                    else if other_ch_pos == Vec3i::new(ch_pos.x, 0, ch_pos.z + 1) { neighbors_data.south.as_ref() }
                    else if other_ch_pos == Vec3i::new(ch_pos.x - 1, 0, ch_pos.z) { neighbors_data.west.as_ref() }
                    else if other_ch_pos == Vec3i::new(ch_pos.x + 1, 0, ch_pos.z) { neighbors_data.east.as_ref() }

                    else if other_ch_pos == Vec3i::new(ch_pos.x - 1, 0, ch_pos.z - 1) { neighbors_data.northwest.as_ref() }
                    else if other_ch_pos == Vec3i::new(ch_pos.x + 1, 0, ch_pos.z - 1) { neighbors_data.northeast.as_ref() }
                    else if other_ch_pos == Vec3i::new(ch_pos.x - 1, 0, ch_pos.z + 1) { neighbors_data.southwest.as_ref() }
                    else { neighbors_data.southeast.as_ref() }
                };

                if let Some(ch) = ch {
                    return ch.get_block_behaviors(other_chunk_block).causes_ambient_occlusion() as u8;
                }
            }

            return chunk_data.get_block_behaviors(other_chunk_block).causes_ambient_occlusion() as u8;
        };

   	    let mut ao_level: u8 = 3;

	    if ch_block.y > Self::CHUNK_SIZE_MINUS_ONE.y || ch_block.y < 0 {
		    return ao_level;
		}


        if dir == Directions::Up {
            ao_level -= get_ao(0.0, face_pos.y, 0.0);

            if vertex == 1 {
                ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, 0.0);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, face_pos.z) }
            }
            else if vertex == 2 {
                ao_level -= get_ao(0.0, face_pos.y, face_pos.z);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, face_pos.y, 0.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y, face_pos.z) }
            }
            else if vertex == 3 {
                ao_level -= get_ao(face_pos.x, face_pos.y, 0.0);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y, face_pos.z - 1.0) }
            }
            else {
                ao_level -= get_ao(0.0, face_pos.y, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, 0.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, face_pos.z - 1.0) }
            }
        }
        else if dir == Directions::Down {
            ao_level -= get_ao(0.0, face_pos.y - 1.0, 0.0);

            if vertex == 2 {
                ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, 0.0);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, face_pos.z) }
            }
            else if vertex == 1 {
                ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, 0.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, face_pos.z) }
            }
            else if vertex == 4 {
                ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, 0.0);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, face_pos.z - 1.0) }
            }
            else {
                ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, 0.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, face_pos.z - 1.0) }
            }
        }
        else if dir == Directions::South {
            ao_level -= get_ao(0.0, 0.0, face_pos.z);

            if vertex == 1 {
                ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, face_pos.z) }
            }
            else if vertex == 2 {
                ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, face_pos.z) }
            }
            else if vertex == 3 {
                ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, 0.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, face_pos.z) }
            }
            else {
                ao_level -= get_ao(0.0, face_pos.y, face_pos.z);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, 0.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y, face_pos.z) }
            }
        }
        else if dir == Directions::North {
            ao_level -= get_ao(0.0, 0.0, face_pos.z - 1.0);

            if vertex == 4 {
                ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, face_pos.z - 1.0) }
            }
            else if vertex == 3 {
                ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, face_pos.z - 1.0) }
            }
            else if vertex == 2 {
                ao_level -= get_ao(0.0, face_pos.y - 1.0, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, 0.0, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, face_pos.z - 1.0) }
            }
            else {
                ao_level -= get_ao(0.0, face_pos.y, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, 0.0, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y, face_pos.z - 1.0) }
            }
        }
        else if dir == Directions::West {
            ao_level -= get_ao(face_pos.x - 1.0, 0.0, 0.0);

            if vertex == 1 {
                ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, 0.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, face_pos.z - 1.0) }
            }
            else if vertex == 2 {
                ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, 0.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, face_pos.z - 1.0) }
            }
            else if vertex == 3 {
                ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, 0.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y - 1.0, face_pos.z) }
            }
            else {
                ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, 0.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x - 1.0, 0.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x - 1.0, face_pos.y, face_pos.z) }
            }
        }
        else if dir == Directions::East {
            ao_level -= get_ao(face_pos.x, 0.0, 0.0);

            if vertex == 4 {
                ao_level -= get_ao(face_pos.x, face_pos.y, 0.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, 0.0, face_pos.z - 1.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y, face_pos.z - 1.0) }
            }
            else if vertex == 3 {
                ao_level -= get_ao(face_pos.x, 0.0, face_pos.z - 1.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, 0.0) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, face_pos.z - 1.0) }
            }
            else if vertex == 2 {
                ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, 0.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, 0.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y - 1.0, face_pos.z) }
            }
            else {
                ao_level -= get_ao(face_pos.x, face_pos.y, 0.0);
                if ao_level > 1 { ao_level -= get_ao(face_pos.x, 0.0, face_pos.z) }
                if ao_level > 2 { ao_level -= get_ao(face_pos.x, face_pos.y, face_pos.z) }
            }
        }

        return ao_level;

    }
}
