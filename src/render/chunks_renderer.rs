use std::{array, cell::RefCell, rc::Rc, sync::Arc};
use ash::vk;

use crate::{
    math::Vec3i,
    render::{
        core::{vulkan_app, GpuBuffer, gpu_buffer::{BufferFlags, BufferResizeMode}},
        GlobalRenderer, Material, MultiMesh,
        multi_mesh::MultiMeshInfo,
        vertices_data::ChunkVertices,

    },
    resources::{ResourcesManager, ThreadWorkerValue},
    world::{
        Chunk,
        chunk::{NeighborsChunksData, NeighborsChunksGetter, chunk_data::ChunkData}
    },
};


#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ChunkInstanceData {
    pub fade_in_effect: f32,
}

pub struct ChunkMeshResult {
    pub vertices: [Vec<ChunkVertices>; ChunkRendererType::RENDERS_COUNT],
    pub indices: [Vec<u32>; ChunkRendererType::RENDERS_COUNT],

    pub chunk_pos: Vec3i,
}

impl ChunkMeshResult {
    pub fn gen_indices(&mut self) {
        for i in 0..ChunkRendererType::RENDERS_COUNT {
            let vertices = &self.vertices[i];

            if vertices.is_empty() { continue }

            ResourcesManager::gen_indices(vertices.len(), &mut self.indices[i]);
        }
    }

    pub fn get_vertices(&mut self, render_type: ChunkRendererType) -> &mut Vec<ChunkVertices> {
        return &mut self.vertices[render_type as usize];
    }

    pub fn is_empty(&self) -> bool {
        for vertices in &self.vertices {
            if !vertices.is_empty() { return false }
        }

        return true;
    }
}

#[derive(Copy, Clone)]
pub enum ChunkRendererType {
    Opaque,
    Alpha,
}

impl ChunkRendererType {
    pub const RENDERS_COUNT: usize = 2;
}

pub struct ChunksRenderer {
    multi_mesh: Option<MultiMesh>,

    materials: Option<[Rc<RefCell<Material>>; ChunkRendererType::RENDERS_COUNT]>,

    instance_buffer: GpuBuffer,
    instances_data: [Vec<ChunkInstanceData>; ChunkRendererType::RENDERS_COUNT],

    mesh_gen_worker: ThreadWorkerValue<ChunkMeshResult, 4>,

    texture_idx: u32,
    //chunk_mesh_vertices_pool: ObjectPool<Vec<ChunkVertices>>,
    //chunk_mesh_indices_pool: ObjectPool<Vec<u32>>,
    frame_mesh_count: i32,
}

impl ChunksRenderer {
    pub fn new() -> Self {
        Self {
            multi_mesh: None,

            materials: None,

            instance_buffer: GpuBuffer::new(),
            instances_data: array::from_fn(|_| Vec::new()),

            mesh_gen_worker: ThreadWorkerValue::new(),

            texture_idx: 0,
            //chunk_mesh_vertices_pool: ObjectPool::new(),
            //chunk_mesh_indices_pool: ObjectPool::new(),
            //
            frame_mesh_count: 8,
        }
    }

    pub fn start(&mut self, resources: &ResourcesManager, global_renderer: &mut GlobalRenderer) {
        let mut multi_mesh =  MultiMesh::new(size_of::<ChunkVertices>());
        multi_mesh.start(BufferFlags::VRAM | BufferFlags::RARE_UPDATE);
        multi_mesh.create_profile(BufferFlags::RAM);

        self.texture_idx = resources.world_texture.get_idx();
        self.multi_mesh = Some(multi_mesh);

        self.materials = Some([
            global_renderer.get_material("chunks"),
            global_renderer.get_material("chunksAlpha"),
        ]);

        self.instance_buffer.create(&mut vulkan_app::get_mut(),
            size_of::<ChunkInstanceData>(),
            std::ptr::null(),
            vk::BufferUsageFlags::UNIFORM_BUFFER | vk::BufferUsageFlags::SHADER_DEVICE_ADDRESS,
            BufferFlags::RAM
        );

        self.mesh_gen_worker.start();
    }

    pub fn cleanup(&mut self) {
        self.multi_mesh.as_mut().unwrap().destroy();

        //self.chunk_mesh_indices_pool.clear();
        //self.chunk_mesh_vertices_pool.clear();
        self.instance_buffer.destroy(&mut vulkan_app::get_mut());
    }

    pub fn update_mesh(&mut self,
        info: &mut MultiMeshInfo,
        mesh_result: &ChunkMeshResult,
        render_type: ChunkRendererType
    ) {
        let multi_mesh = self.multi_mesh.as_mut().unwrap();

        multi_mesh.remove_mesh(info);

        *info = multi_mesh.add_mesh(
            &mesh_result.vertices[render_type as usize],
            &mesh_result.indices[render_type as usize],
        );
    }

    pub fn dispose_mesh(&mut self, info: &mut MultiMeshInfo) {
        self.multi_mesh.as_mut().unwrap().remove_mesh(info);
    }

    pub fn record_draw(&mut self,
        info: MultiMeshInfo,
        instance_data: ChunkInstanceData,
        render_type: ChunkRendererType
    ) {
        if info.is_empty() { return }

        let multi_mesh = self.multi_mesh.as_mut().unwrap();

        multi_mesh.record_mesh_info(info, render_type as usize);
        self.instances_data[render_type as usize].push(instance_data);
    }

    pub fn draw(&mut self, global_renderer: &mut GlobalRenderer) {
        self.frame_mesh_count = 8;

        let multi_mesh = self.multi_mesh.as_mut().unwrap();

        let mut offset_idx = 0;

        for i in 0..ChunkRendererType::RENDERS_COUNT {
            multi_mesh.update_profile(i);

            if multi_mesh.get_profile_draw_count(i) > 0 {
                self.instance_buffer.update_and_resize(&mut vulkan_app::get_mut(),
                    self.instances_data[i].len() * size_of::<ChunkInstanceData>(),
                    offset_idx * size_of::<ChunkInstanceData>(),
                    self.instances_data[i].as_ptr() as _,
                    BufferResizeMode::Discard
                );
            }


            let device_address = self.instance_buffer.get_device_address(global_renderer.frame_index);
            let offset = offset_idx as u32;

            global_renderer.set_push_constant(&device_address);
            global_renderer.set_push_constant(&offset);
            global_renderer.set_push_constant(&self.texture_idx);
            global_renderer.draw_multi_mesh(multi_mesh, &mut self.materials.as_mut().unwrap()[i].borrow_mut(), i);

            offset_idx += self.instances_data[i].len();
            self.instances_data[i].clear();
        }
    }

    pub fn stop_mesh_worker(&mut self) {
        self.mesh_gen_worker.stop();
    }

    pub fn process_mesh_gen(&mut self) {
        self.mesh_gen_worker.process_tasks();
    }

    pub fn clean_worker(&mut self) {
        self.mesh_gen_worker.clear();
    }

    pub fn get_generated_mesh(&mut self) -> Option<ChunkMeshResult> {
        if self.frame_mesh_count > 0 {
            let result = self.mesh_gen_worker.get_finalized_task();

            if result.is_some() {
                self.frame_mesh_count -= 1;
            }

            return result;
        }

        return None;
    }

    pub fn gen_mesh(&mut self,
        neighbors: &NeighborsChunksGetter,
        chunk_data: Arc<ChunkData>,
        chunk_pos: Vec3i
    ) {
        //let vertices = array::from_fn(|_| self.chunk_mesh_vertices_pool.get_or(|| Vec::new()));
        //let indices = array::from_fn(|_| self.chunk_mesh_indices_pool.get_or(|| Vec::new()));

        let neighbors_data = NeighborsChunksData::new_from_neighrbors(neighbors);

        // create chunk mesh async
        self.mesh_gen_worker.add_task(move || {
            let mut mesh_result = ChunkMeshResult {
                vertices: array::from_fn(|_| Vec::new()),
                indices: array::from_fn(|_| Vec::new()),

                chunk_pos,
            };

            Chunk::gen_mesh(chunk_data, neighbors_data, &mut mesh_result);
            mesh_result.gen_indices();

            return mesh_result;
        });
    }

    pub fn restore_mesh_result(&mut self, mesh_result: ChunkMeshResult) {
        //for mut vertices in mesh_result.vertices {
        //    vertices.clear();
        //    self.chunk_mesh_vertices_pool.restore(vertices);
        //}

        //for mut indices in mesh_result.indices {
        //    indices.clear();
        //    self.chunk_mesh_indices_pool.restore(indices);
        //}
    }
}
