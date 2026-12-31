use ash::vk;
use crate::render::core::vulkan_app;

use super::{raw_texture::RawTexture, vulkan_app::VulkanApp};
use super::vkutl;


struct BufferLayoutInfo {
    buffers: [vk::Buffer; vkutl::FRAMES_COUNT],

    descriptor_type: vk::DescriptorType,
}

pub struct DescriptorSets {
    buffers_layout: Vec<BufferLayoutInfo>,

    buffers_descriptor_set: [vk::DescriptorSet; vkutl::FRAMES_COUNT],
    buffers_descriptor_layout: vk::DescriptorSetLayout,

    textures_descriptor_set: vk::DescriptorSet,
    textures_descriptor_layout: vk::DescriptorSetLayout,

    descriptor_pool: vk::DescriptorPool,

    end_image_index: u32,
    free_indices: Vec<u32>,

    deleted_indices: Vec<(usize, u32)>,
}

impl DescriptorSets {
    pub const DESCRIPTORS_COUNT: usize = 2;
    pub const MAX_INDEXING_TEXTURE: u32 = 1000;

    pub fn new() -> Self {
        Self {
            buffers_layout: Vec::new(),

            buffers_descriptor_set: [vk::DescriptorSet::null(); vkutl::FRAMES_COUNT],
            buffers_descriptor_layout: vk::DescriptorSetLayout::null(),

            textures_descriptor_set: vk::DescriptorSet::null(),
            textures_descriptor_layout: vk::DescriptorSetLayout::null(),

            descriptor_pool: vk::DescriptorPool::null(),

            end_image_index: 0,
            free_indices: Vec::new(),

            deleted_indices: Vec::new()
        }
    }

    pub fn get_descriptors(&self, frame_index: usize) -> [vk::DescriptorSet; Self::DESCRIPTORS_COUNT] {
        [self.buffers_descriptor_set[frame_index], self.textures_descriptor_set]
    }

    pub fn get_layouts(&self) -> [vk::DescriptorSetLayout; Self::DESCRIPTORS_COUNT] {
        [self.buffers_descriptor_layout, self.textures_descriptor_layout]
    }

    pub fn create(&mut self, app: &VulkanApp) {
        const POOL_SIZES: [vk::DescriptorPoolSize; 2] = [
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_BUFFER,
                descriptor_count: 1 * vkutl::FRAMES_COUNT as u32
            },
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
                descriptor_count: 1000
            },
        ];


        let pool_info = vk::DescriptorPoolCreateInfo::default()
            .pool_sizes(&POOL_SIZES)
            .max_sets(3)
            .flags(vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND);


        self.descriptor_pool = unsafe {
            app.ash.device.create_descriptor_pool(&pool_info, None).expect("Failed to create descriptor pool!")
        };

        self.create_textures_descriptor(app);
        self.create_buffers_descriptor(app);
    }

    pub fn begin_frame(&mut self) {
        for i in 0..self.deleted_indices.len() {
            if self.deleted_indices[i].0 > 0 {
                self.deleted_indices[i].0 -= 1;
            }
        }

        for i in (0..self.deleted_indices.len()).rev() {
            if self.deleted_indices[i].0 == 0 {
                self.deleted_indices.swap_remove(i);
            }
        }
    }

    pub fn remove_texture(&mut self, texture: &mut RawTexture) {
        self.deleted_indices.push((vkutl::SWAPCHAIN_IMAGES_COUNT + 1, texture.indexing_idx));

        self.free_indices.push(texture.indexing_idx);
        texture.indexing_idx = u32::MAX;
    }

    pub fn destroy(&mut self, app: &mut VulkanApp) {
        app.resources_destroyer.destroy_descriptor_set_layout(&mut self.buffers_descriptor_layout);
        app.resources_destroyer.destroy_descriptor_set_layout(&mut self.textures_descriptor_layout);
    }

    pub fn add_texture(&mut self, raw_texture: &mut RawTexture) {
        let arr_index = self.get_free_image_index();

        raw_texture.indexing_idx = arr_index;

        let image_info = [ vk::DescriptorImageInfo {
            sampler: raw_texture.sampler,
            image_view: raw_texture.image_view,
            image_layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        }];

        let writer = vk::WriteDescriptorSet::default()
            .dst_set(self.textures_descriptor_set)
            .dst_binding(0)
            .dst_array_element(arr_index)
            .image_info(&image_info)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER);

        unsafe { vulkan_app::get().ash.device.update_descriptor_sets(&[writer], &[]) }
    }

    pub fn add_ubo(&mut self, buffers: [vk::Buffer; vkutl::FRAMES_COUNT]) -> &mut Self {
        self.buffers_layout.push(BufferLayoutInfo {
            buffers,

            descriptor_type: vk::DescriptorType::UNIFORM_BUFFER,
        });

        self
    }

    fn create_textures_descriptor(&mut self, app: &VulkanApp) {
        let layout_binding = [ vk::DescriptorSetLayoutBinding::default()
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(Self::MAX_INDEXING_TEXTURE)
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
        ];

        let binding_flags = [ vk::DescriptorBindingFlags::UPDATE_AFTER_BIND ];

        let binding_flags_info = vk::DescriptorSetLayoutBindingFlagsCreateInfo::default()
            .binding_flags(&binding_flags);

        let mut layout_info = vk::DescriptorSetLayoutCreateInfo::default();
        layout_info.p_next = &binding_flags_info as *const _ as _;
        layout_info.flags = vk::DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL;
        layout_info.binding_count = 1;
        layout_info.p_bindings = layout_binding.as_ptr();

        self.textures_descriptor_layout = unsafe {
            app.ash.device.create_descriptor_set_layout(&layout_info, None).expect("Failed to create descriptor set layout!")
        };

        // create descriptor sets
        let set_layouts = [ self.textures_descriptor_layout ];

        let alloc_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts);

        self.textures_descriptor_set = unsafe {
            app.ash.device.allocate_descriptor_sets(&alloc_info).expect("Failed to allocate descriptor set!")[0]
        };
    }

    fn create_buffers_descriptor(&mut self, app: &VulkanApp) {
        let mut layouts_bindings: Vec<vk::DescriptorSetLayoutBinding> = Vec::with_capacity(self.buffers_layout.len());

        for layout in &self.buffers_layout {
            let mut layout_binding = vk::DescriptorSetLayoutBinding::default();
            layout_binding.binding = 0;
            layout_binding.descriptor_type = layout.descriptor_type;
            layout_binding.stage_flags = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
            layout_binding.descriptor_count = 1;

            layouts_bindings.push(layout_binding);
        }

        let layout_info = vk::DescriptorSetLayoutCreateInfo::default()
            .bindings(&layouts_bindings);

        self.buffers_descriptor_layout = unsafe {
            app.ash.device.create_descriptor_set_layout(&layout_info, None).expect("Failed to create descriptor set layout!")
        };


        // create descriptor sets
        let set_layouts = [self.buffers_descriptor_layout; vkutl::FRAMES_COUNT];

        let alloc_info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.descriptor_pool)
            .set_layouts(&set_layouts);

        let descriptor_sets = unsafe {
            app.ash.device.allocate_descriptor_sets(&alloc_info).expect("Failed to allocate descriptor set!")
        };

        for i in 0..vkutl::FRAMES_COUNT {
            self.buffers_descriptor_set[i] = descriptor_sets[i];
        }


        // update descriptor set
        let mut descriptor_writes = Vec::<vk::WriteDescriptorSet>::with_capacity(self.buffers_layout.len());
        let mut ubo_infos = vec![vk::DescriptorBufferInfo::default(); self.buffers_layout.len()];

        for i in 0..vkutl::FRAMES_COUNT {
            let mut ubos_index = 0;

            for info in &self.buffers_layout {
                ubo_infos[ubos_index] = vk::DescriptorBufferInfo {
                    offset: 0,
                    buffer: info.buffers[i],
                    range: vk::WHOLE_SIZE,
                };

                let mut writer = vk::WriteDescriptorSet::default();
                writer.dst_set = self.buffers_descriptor_set[i];
                writer.dst_binding = 0;
                writer.descriptor_type = info.descriptor_type;
                writer.descriptor_count = 1;
                writer.p_buffer_info = &ubo_infos[ubos_index];

                ubos_index += 1;

                descriptor_writes.push(writer);
            }

            unsafe { app.ash.device.update_descriptor_sets(&descriptor_writes, &[]) }

            descriptor_writes.clear();
        }
    }

    fn get_free_image_index(&mut self) -> u32 {
        if let Some(index) = self.free_indices.pop() {
            return index;
        }

        let index = self.end_image_index;
        self.end_image_index += 1;

        return index;
    }
}
