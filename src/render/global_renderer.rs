use std::{array, cell::RefCell, collections::HashMap, mem::offset_of, rc::Rc};
use ash::{vk, vk::Handle};
use strum::EnumCount;

use crate::{
    math::{Color4b, Vec3},
    render::{
        DrawInfo, Material, Mesh, MultiMesh, Texture, Ubo, core::{
            DescriptorSets,
            RawTexture,
            VulkanApp,
            gpu_buffer::{BufferFlags, BufferResizeMode},
            vkutl,
            vulkan_app
        },
        shader_type_alignment::ShaderTypeAlignment,
        draw_info::DrawType,
        material::{MaterialType, VertexAttribInfo},
        mesh::BuffersTypes,
        vertices_data::{
            BlockItemVertices,
            ChunkVertices,
            CloudsVertices,
            EntitiesCubesVertices,
            GlobalUboData,
            OUTLINE_CUBE_INDICES,
            OUTLINE_CUBE_VERTICES,
            OutlineCubeVertices,
            ParticlesVertices,
            SkyBodiesVertices,
            SpritesVertices,
            TextVertices,
        },
    },
    resources::ShadersCompiler,
};

const ERROR_TEXTURE_DATA: [u8; 4 * 4] = [
    0xFF, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0xFF,
    0x00, 0x00, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF
];

pub struct GlobalRenderer {
    pub global_pipeline_layout: vk::PipelineLayout,
    pub global_ubo: Ubo<GlobalUboData>,
    descriptor_sets: DescriptorSets,

    pub shaders_compiler: ShadersCompiler,

    draw_count: u32,

    error_texture: Texture,

    outline_cubes_renderer: Option<(Mesh, Rc<RefCell<Material>>)>,
    outline_cubes_instance_data: Vec<OutlineCubeVertices>,

    materials: HashMap<&'static str, Rc<RefCell<Material>>>,

    draw_list: [Vec<DrawInfo>; MaterialType::COUNT],

    push_constant_slots: Vec<(u8, [u8; vkutl::MAX_PUSH_CONSTANT_SIZE])>,
    push_constant_idx: i32,

    pub frame_index: usize,
}

impl GlobalRenderer {
    pub fn new() -> Self {
        Self {
            global_pipeline_layout: vk::PipelineLayout::null(),
            global_ubo: Ubo::new(),
            descriptor_sets: DescriptorSets::new(),

            shaders_compiler: ShadersCompiler::new(),

            draw_count: 0,

            error_texture: Texture::new(),
            outline_cubes_renderer: None,
            outline_cubes_instance_data: Vec::new(),

            materials: HashMap::new(),

            draw_list: array::from_fn(|_| Vec::new()),

            push_constant_slots: Vec::new(),
            push_constant_idx: -1,

            frame_index: 0,
        }
    }

    pub fn start(&mut self ,shaders_path: &str) {
        self.shaders_compiler.start(shaders_path.to_string());

        self.global_ubo.create(BufferFlags::RAM);

        self.descriptor_sets.add_ubo(self.global_ubo.buffer.get_all_buffers());
        self.descriptor_sets.create(&vulkan_app::get());

        self.error_texture = Texture::from_pixels(self, &ERROR_TEXTURE_DATA, 2, 2);

        // every pipelines layouts support push constants
        let push_constant_range = [vk::PushConstantRange {
            stage_flags: vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
            offset: 0,
            size: vkutl::MAX_PUSH_CONSTANT_SIZE as u32
        }];

        let descriptors_layout = self.descriptor_sets.get_layouts();

        let create_info = &vk::PipelineLayoutCreateInfo::default()
            .set_layouts(&descriptors_layout)
            .push_constant_ranges(&push_constant_range);

        self.global_pipeline_layout = unsafe {
            vulkan_app::get().ash.device.create_pipeline_layout(&create_info, None).expect("Failed to create pipeline layout!")
        };

        // create pipelines
        {
            let mut material = Material::new("chunk", MaterialType::ChunksOpaque);
            material.set_blend(true);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(size_of::<ChunkVertices>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(ChunkVertices, vertices))
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(ChunkVertices, normal))
                .add_attribute(vk::Format::R32G32_SFLOAT, offset_of!(ChunkVertices, uv))
                .add_attribute(vk::Format::R8_UINT, offset_of!(ChunkVertices, flags))
                .add_attribute(vk::Format::R8_UINT, offset_of!(ChunkVertices, light))
            );

            self.materials.insert("chunks", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new("chunk", MaterialType::ChunksAlpha);
            material.set_blend(true);
            material.set_cull_mode(vk::CullModeFlags::NONE);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(size_of::<ChunkVertices>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(ChunkVertices, vertices))
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(ChunkVertices, normal))
                .add_attribute(vk::Format::R32G32_SFLOAT, offset_of!(ChunkVertices, uv))
                .add_attribute(vk::Format::R8_UINT, offset_of!(ChunkVertices, flags))
                .add_attribute(vk::Format::R8_UINT, offset_of!(ChunkVertices, light))
            );

            self.materials.insert("chunksAlpha", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new("ui/sprites", MaterialType::Ui);
            material.set_blend(true);
            material.set_depth_test(false);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(4 * size_of::<f32>(), false)
                .add_attribute( vk::Format::R32G32B32A32_SFLOAT, 0)
                .add_vertex(size_of::<SpritesVertices>(), true)
                .add_attribute(vk::Format::R16G16_SINT, offset_of!(SpritesVertices, position))
                .add_attribute(vk::Format::R16G16_SINT, offset_of!(SpritesVertices, size))
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(SpritesVertices, uv))
                .add_attribute(vk::Format::R8G8B8A8_UINT, offset_of!(SpritesVertices, color))
                .add_attribute(vk::Format::R32_UINT, offset_of!(SpritesVertices, texture_idx))
            );

            self.materials.insert("ui/sprites", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new("ui/text", MaterialType::Ui);
            material.set_blend(true);
            material.set_depth_test(false);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(4 * size_of::<f32>(), false)
                .add_attribute( vk::Format::R32G32B32A32_SFLOAT, 0)
                .add_vertex(size_of::<TextVertices>(), true)
                .add_attribute(vk::Format::R16G16_SINT, offset_of!(TextVertices, position))
                .add_attribute(vk::Format::R8G8_UINT, offset_of!(TextVertices, size))
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(TextVertices, uv))
                .add_attribute(vk::Format::R16G16_SINT, offset_of!(TextVertices, advance))
                .add_attribute(vk::Format::R8G8B8_UINT, offset_of!(TextVertices, color))
                .add_attribute(vk::Format::R32_UINT, offset_of!(TextVertices, texture_idx))
            );

            self.materials.insert("ui/text", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new("sky/clouds", MaterialType::GenericObject);
            material.set_blend(true);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(7 * size_of::<i8>(), false)
                .add_attribute(vk::Format::R8G8B8_SINT, 0)
                .add_attribute(vk::Format::R8G8B8_SINT, 3 * size_of::<i8>())
                .add_attribute(vk::Format::R8_SINT, 6 * size_of::<i8>())
                .add_vertex(size_of::<CloudsVertices>(), true)
                .add_attribute(vk::Format::R32G32_SFLOAT, offset_of!(CloudsVertices, position))
                .add_attribute(vk::Format::R8_UINT, offset_of!(CloudsVertices, cullface))
            );

            self.materials.insert("clouds", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new("sky/dome", MaterialType::Sky);
            material.set_depth_test(false);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(size_of::<Vec3>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, 0)
            );

            self.materials.insert("sky/dome", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new(r"blockSelection", MaterialType::GenericObject);
            material.set_blend(true);
            material.set_topology(vk::PrimitiveTopology::LINE_LIST);
            material.set_line_width(3.0);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(3, false)
                .add_attribute(vk::Format::R8G8B8_SINT, 0)
            );

            self.materials.insert("blockSelection", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new("sky/celestialBodies", MaterialType::Sky);
            material.set_blend(true);
            material.set_depth_test(false);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(5 * size_of::<f32>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, 0)
                .add_attribute(vk::Format::R32G32_SFLOAT, 3 * size_of::<f32>())
                .add_vertex(size_of::<SkyBodiesVertices>(), true)
                .add_attribute_matrix(offset_of!(SkyBodiesVertices, matrix))
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(SkyBodiesVertices, uv))
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(SkyBodiesVertices, color))
            );

            self.materials.insert("sky/celestialBodies", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new(r"particles", MaterialType::Particle);
            material.set_blend(true);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(5 * size_of::<f32>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, 0)
                .add_attribute(vk::Format::R32G32_SFLOAT, 3 * size_of::<f32>())
                .add_vertex(size_of::<ParticlesVertices>(), true)
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(ParticlesVertices, position))
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(ParticlesVertices, scale))
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(ParticlesVertices, rotation))
                .add_attribute(vk::Format::R32G32B32A32_SFLOAT, offset_of!(ParticlesVertices, uv))
                .add_attribute(vk::Format::R32_UINT, offset_of!(ParticlesVertices, texture_idx))
                .add_attribute(vk::Format::R8_UINT, offset_of!(ParticlesVertices, light_levels))
            );

            self.materials.insert("particles", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new(r"firstPerson", MaterialType::FirstPerson);
            material.set_blend(true);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(size_of::<BlockItemVertices>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(BlockItemVertices, vertices))
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(BlockItemVertices, normal))
                .add_attribute(vk::Format::R32G32_SFLOAT, offset_of!(BlockItemVertices, uv))
            );

            self.materials.insert("firstPerson", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new("entities", MaterialType::GenericObject);
            material.set_blend(true);
            material.set_cull_mode(vk::CullModeFlags::NONE);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(size_of::<f32>() * 9, false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, 0)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, size_of::<f32>() * 3)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, size_of::<f32>() * 6)
                .add_vertex(size_of::<EntitiesCubesVertices>(), true)
                .add_attribute_array_vec4(offset_of!(EntitiesCubesVertices, up_tex_coords), 6)
                .add_attribute(vk::Format::R32G32_UINT, offset_of!(EntitiesCubesVertices, color))
                .add_attribute(vk::Format::R8_UINT, offset_of!(EntitiesCubesVertices, light_levels))
                .add_attribute_matrix(offset_of!(EntitiesCubesVertices, local_matrix))
            );

            self.materials.insert("entities", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new(r"outlineCube", MaterialType::GenericObject);
            material.set_blend(true);
            material.set_topology(vk::PrimitiveTopology::LINE_LIST);
            material.set_line_width(2.0);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(3, false)
                .add_attribute(vk::Format::R8G8B8_SINT, 0)
                .add_vertex(size_of::<OutlineCubeVertices>(), true)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(OutlineCubeVertices, position))
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(OutlineCubeVertices, size))
                .add_attribute(vk::Format::R8G8B8A8_UINT, offset_of!(OutlineCubeVertices, color))
            );

            self.materials.insert("outlineCube", Rc::new(RefCell::new(material)));
        }
        {
            let mut material = Material::new(r"itemDrop", MaterialType::GenericObject);
            material.set_blend(true);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(size_of::<BlockItemVertices>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(BlockItemVertices, vertices))
                .add_attribute(vk::Format::R32G32B32_SFLOAT, offset_of!(BlockItemVertices, normal))
                .add_attribute(vk::Format::R32G32_SFLOAT, offset_of!(BlockItemVertices, uv))
            );

            self.materials.insert("itemDrop", Rc::new(RefCell::new(material)));
        }

        {
            let (mut mesh, material) = self.create_mesh_and_get_material("outlineCube");
            mesh.set(&OUTLINE_CUBE_VERTICES, &OUTLINE_CUBE_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);
            mesh.create_instance_buffer(size_of::<OutlineCubeVertices>(), None, BufferFlags::VRAM);
            self.outline_cubes_renderer = Some((mesh, material));
        }
        {
            let mut material = Material::new("sky/sunAzimuty", MaterialType::Sky);
            material.set_depth_test(false);
            material.set_blend(true);
            material.set_attributes_info(*VertexAttribInfo::default()
                .add_vertex(size_of::<Vec3>(), false)
                .add_attribute(vk::Format::R32G32B32_SFLOAT, 0)
            );

            self.materials.insert("sky/sunAzimuty", Rc::new(RefCell::new(material)));
        }
    }

    pub fn cleanup(&mut self) {
        self.descriptor_sets.destroy(&mut vulkan_app::get_mut());
        self.global_ubo.destroy();
    }

    pub fn get_material(&self, name: &'static str) -> Rc<RefCell<Material>> { self.materials.get(name).unwrap().clone() }
    pub fn get_draw_count(&self) -> u32 { self.draw_count }

    pub fn create_mesh_and_get_material(&self, name: &'static str) -> (Mesh, Rc<RefCell<Material>>) { (Mesh::new(), self.get_material(name)) }

    pub fn register_texture(&mut self, raw_texture: &mut RawTexture) {
        self.descriptor_sets.add_texture(raw_texture);
    }

    pub fn delete_texture(&mut self, raw_texture: &mut RawTexture) {
        self.descriptor_sets.remove_texture(raw_texture);

        raw_texture.destroy(&mut vulkan_app::get_mut());
    }

    pub fn set_push_constant<T: ShaderTypeAlignment>(&mut self, data: *const T) {
        assert!(size_of::<T>() <= vkutl::MAX_PUSH_CONSTANT_SIZE);

        let size = T::ALIGNMENT;

        // if equal -1 then get a new slot, else the update current slot
        if self.push_constant_idx == -1 {
            self.push_constant_idx = self.push_constant_slots.len() as i32;
            self.push_constant_slots.push((0, [0; vkutl::MAX_PUSH_CONSTANT_SIZE]));
        }

        let (push_size, push_data) = &mut self.push_constant_slots[self.push_constant_idx as usize];
        let offset = *push_size as usize;

        debug_assert!(offset + size <= vkutl::MAX_PUSH_CONSTANT_SIZE, "push constant size not valid");

        *push_size += size as u8;

        unsafe {
            std::ptr::copy_nonoverlapping(data as _, push_data.as_mut_ptr().byte_add(offset), size);
        }
    }

    pub fn draw_outline_cube(&mut self, position: Vec3, size: Vec3, color: Color4b) {
        self.outline_cubes_instance_data.push(OutlineCubeVertices {
            position,
            size,
            color
        });
    }

    pub fn draw_multi_mesh(&mut self, multi_mesh: &MultiMesh, material: &mut Material, profile_idx: usize) {
        self.prepare_draw_info(
            material,
            multi_mesh.get_buffers(self.frame_index, profile_idx),
            DrawType::Indirect(multi_mesh.get_profile_draw_count(profile_idx))
        );
    }

    pub fn draw_instanced(&mut self, mesh: &Mesh, material: &mut Material, instance_count: usize) {
        self.prepare_draw_info(
            material,
            mesh.get_raw_buffers(self.frame_index),
            DrawType::Default(mesh.get_index_count(), instance_count as u32)
        );
    }

    pub fn draw_instanced_with_buffer<T>(&mut self,
        mesh: &mut Mesh,
        material: &mut Material,
        instance_data: &mut Vec<T>,
        resize_mode: BufferResizeMode
    ) {
        if self.prepare_draw_info(
            material,
            mesh.get_raw_buffers(self.frame_index),
            DrawType::Default(mesh.get_index_count(), instance_data.len() as u32)
        ) {
            mesh.update_instance_buffer(&instance_data, resize_mode);
            instance_data.clear();
        }
    }

    pub fn draw(&mut self, mesh: &Mesh, material: &mut Material) {
        self.prepare_draw_info(
            material,
            mesh.get_raw_buffers(self.frame_index),
            DrawType::Default(mesh.get_index_count(), 1)
        );
    }



    pub fn begin(&mut self) {
        self.push_constant_slots.clear();

        for list in &mut self.draw_list {
            list.clear();
        }

        self.frame_index = vulkan_app::get().frame_index;

        self.descriptor_sets.begin_frame();
    }

    pub fn end(&mut self) {
        self.draw_count = 0;

        self.global_ubo.flush_all_data();


        {
            let (mut mesh, material) = std::mem::take(&mut self.outline_cubes_renderer).unwrap();
            let mut instance_data = std::mem::take(&mut self.outline_cubes_instance_data);

            self.draw_instanced_with_buffer(&mut mesh, &mut material.borrow_mut(), &mut instance_data, BufferResizeMode::Discard);

            self.outline_cubes_renderer = Some((mesh, material));
            self.outline_cubes_instance_data = instance_data;
        }

        let mut app = vulkan_app::get_mut();
        app.render_pass_begin();


        self.draw_list[MaterialType::GenericObject as usize].sort();

        unsafe {
            app.ash.device.cmd_bind_descriptor_sets(app.get_graphics_cmd(),
                vk::PipelineBindPoint::GRAPHICS,
                self.global_pipeline_layout,
                0,
                &self.descriptor_sets.get_descriptors(self.frame_index),
                &[]
            );
        }

        for i in 0..self.draw_list.len() {
            // clear the depth buffer
            if i == MaterialType::FirstPerson as usize {
                unsafe {
                    let mut clear_att = vk::ClearAttachment::default();
                    clear_att.aspect_mask = vk::ImageAspectFlags::DEPTH;
                    clear_att.clear_value = vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 } };
                    clear_att.color_attachment = 0;

                    let mut rect =  vk::ClearRect::default();
                    rect.rect = vk::Rect2D::default().extent(app.swapchain_info.extent);
                    rect.base_array_layer = 0;
                    rect.layer_count = 1;

                    app.ash.device.cmd_clear_attachments(app.get_graphics_cmd(), &[clear_att], &[rect]);
                }
            }

            self.draw_count += self.process_draw_list(&app, &self.draw_list[i]);
        }
    }

    fn process_draw_list(&self, app: &VulkanApp, draw_list: &Vec<DrawInfo>) -> u32 {
        let mut current_pipeline = vk::Pipeline::null();
        let mut objects_count = 0;
        let command_buffer = app.get_graphics_cmd();
        let device = &app.ash.device;

        unsafe {
            for draw_info in draw_list {
                if current_pipeline != draw_info.pipeline {
                    current_pipeline = draw_info.pipeline;

                    device.cmd_bind_pipeline(command_buffer,
                        vk::PipelineBindPoint::GRAPHICS,
                        current_pipeline
                    );
                }

                if draw_info.push_constant_idx != -1 {
                    let (push_size, push_data) = &self.push_constant_slots[draw_info.push_constant_idx as usize];

                    device.cmd_push_constants(command_buffer,
                        self.global_pipeline_layout,
                        vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                        0,
                        &push_data[0..*push_size as usize]
                    );
                }


                let offsets = [0u64; vkutl::MAX_VERTEX_BINDING_COUNT];


                device.cmd_bind_index_buffer(command_buffer,
                    draw_info.index_buffer,
                    0,
                    vk::IndexType::UINT32
                );

                if let DrawType::Default(index_count, instance_count) = draw_info.draw_type {
                    let count = if draw_info.buffers[BuffersTypes::Custom as usize].is_null() { 1 } else { 2 };

                    device.cmd_bind_vertex_buffers(command_buffer,
                        0,
                        &draw_info.buffers[..count],
                        &offsets[..count],
                    );

                    device.cmd_draw_indexed(command_buffer,
                        index_count,
                        instance_count,
                        0, 0, 0
                    );
                }
                else if let DrawType::Indirect(draw_count) = draw_info.draw_type {
                    device.cmd_bind_vertex_buffers(command_buffer,
                        0,
                        &draw_info.buffers[..1],
                        &offsets[..1],
                    );

                    device.cmd_draw_indexed_indirect(command_buffer,
                        draw_info.buffers[BuffersTypes::Custom as usize],
                        0,
                        draw_count,
                        size_of::<vk::DrawIndexedIndirectCommand>() as u32
                    );
                }

                objects_count += 1;
            }
        }

        return objects_count;
    }

    fn prepare_draw_info(&mut self,
        material: &mut Material,
        buffers: [vk::Buffer; vkutl::MAX_BUFFERS_REQUIRED_TO_DRAW_COUNT],
        draw_type: DrawType
    ) -> bool {
        let push_constant_idx = self.push_constant_idx;
        self.push_constant_idx = -1;

        match draw_type {
            DrawType::Default(index_count, instance_count) => if index_count == 0 || instance_count == 0 { return false }
            DrawType::Indirect(draw_count) => if draw_count == 0 { return false }
        }

        let pipeline = if let Some(info) = material.get_draw_info(self) { info } else { return false };

        let draw_info = DrawInfo {
            pipeline,

            buffers: [buffers[BuffersTypes::Vertex as usize], buffers[BuffersTypes::Custom as usize]],
            index_buffer: buffers[BuffersTypes::Index as usize],

            draw_type,

            push_constant_idx,
        };

        self.draw_list[material.get_type() as usize].push(draw_info);

        return true;
    }
}
