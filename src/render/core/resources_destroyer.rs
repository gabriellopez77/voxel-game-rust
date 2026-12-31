use crate::{
    render::core::{
        vkutl,
        global_staging_buffer::GlobalStagingBuffer,
        vulkan_app::AshInstances
    },
    resources::buffer_arena::RangeInfo
};

use ash::vk;


#[derive(Clone, Copy)]
enum GarbageType {
    Buffer([vk::Buffer; vkutl::FRAMES_COUNT], [vk_mem::Allocation; vkutl::FRAMES_COUNT], [bool; vkutl::FRAMES_COUNT]),
    Image(vk::Image, vk_mem::Allocation, vk::ImageView, vk::Sampler),
    DescriptorSetLayout(vk::DescriptorSetLayout),
    GraphicsPipeline(vk::Pipeline),
    GlobalStagingBufferRange(RangeInfo),
}

impl GarbageType {
    pub fn destroy(&mut self, ash_instances: &AshInstances, vma: &vk_mem::Allocator, gsb: &mut GlobalStagingBuffer) {
        unsafe {
            match self {
                GarbageType::Buffer(buffers, allocations, need_unmap) => {
                    for i in 0..vkutl::FRAMES_COUNT {
                        if need_unmap[i] {
                            vma.unmap_memory(&mut allocations[i])
                        }

                        vma.destroy_buffer(buffers[i], &mut allocations[i]);
                    }
                }
                GarbageType::Image(image, allocation, image_view, image_sampler) => {
                    ash_instances.device.destroy_image_view(*image_view, None);
                    ash_instances.device.destroy_sampler(*image_sampler, None);
                    vma.destroy_image(*image, allocation);
                }
                GarbageType::DescriptorSetLayout(layout) => ash_instances.device.destroy_descriptor_set_layout(*layout, None),
                GarbageType::GraphicsPipeline(pipeline) => ash_instances.device.destroy_pipeline(*pipeline, None),
                GarbageType::GlobalStagingBufferRange(range) => gsb.deallocate(range),
            }
        }
    }
}

pub struct ResourcesDestroyer {
    garbage_list_pool: Vec<Vec<GarbageType>>,
    garbage_lists: Vec<(usize, Vec<GarbageType>)>,
    current_gargabe_list: Vec<GarbageType>,
}

impl ResourcesDestroyer {
    pub fn new() -> Self {
        Self {
            garbage_list_pool: Vec::new(),
            garbage_lists: Vec::new(),
            current_gargabe_list: Vec::new(),
        }
    }

    pub fn begin_frame(&mut self,
        frame_count: usize,
        ash_instances: &AshInstances,
        vma: &vk_mem::Allocator,
        gsb: &mut GlobalStagingBuffer
    ) {
        for i in (0..self.garbage_lists.len()).rev() {
            if frame_count > self.garbage_lists[i].0 {
                let (_, mut garbage_list) = self.garbage_lists.swap_remove(i);

                for garbage in &mut garbage_list {
                    garbage.destroy(ash_instances, vma, gsb);
                }

                garbage_list.clear();

                // saves the list in pool to avoid allocate new lists
                self.garbage_list_pool.push(garbage_list);
            }
        }
    }

    pub fn destroy_current_list(&mut self,
        ash_instances: &AshInstances,
        vma: &vk_mem::Allocator,
        gsb: &mut GlobalStagingBuffer
    ) {
        for garbage in &mut self.current_gargabe_list {
            garbage.destroy(ash_instances, vma, gsb);
        }
    }

    pub fn end_frame(&mut self, frame_count: usize) {
        if !self.current_gargabe_list.is_empty() {
            // try to take a new allocated list or create a new list
            let new_list = self.garbage_list_pool.pop().unwrap_or(Vec::new());

            // 'self.current_gargabe_list' now is the list of previous frame, then replace by the new list
            let old_list = std::mem::replace(&mut self.current_gargabe_list, new_list);
            self.garbage_lists.push((frame_count + vkutl::SWAPCHAIN_IMAGES_COUNT, old_list));
        }
    }

    pub fn push_buffer(&mut self,
        buffers: &mut [vk::Buffer; vkutl::FRAMES_COUNT],
        allocations: &mut [vk_mem::Allocation; vkutl::FRAMES_COUNT],
        mapped_memories: &mut [*mut u8; vkutl::FRAMES_COUNT]
    ) {
        // if null then do not need unmap the memory
        let need_unmap = mapped_memories.map(|x| !x.is_null());

        self.current_gargabe_list.push(GarbageType::Buffer(*buffers, *allocations, need_unmap));

        buffers.fill(vk::Buffer::null());
        allocations.fill(vkutl::null_allocation());
        mapped_memories.fill(std::ptr::null_mut());
    }

    pub fn destroy_image(&mut self,
        image: &mut vk::Image,
        allocation: &mut vk_mem::Allocation,
        image_view: &mut vk::ImageView,
        sampler: &mut vk::Sampler
    ) {
        self.current_gargabe_list.push(GarbageType::Image(*image, *allocation, *image_view, *sampler));

        *image = vk::Image::null();
        *allocation = vkutl::null_allocation();
        *image_view = vk::ImageView::null();
        *sampler = vk::Sampler::null();
    }

    pub fn destroy_graphics_pipeline(&mut self, pipeline: &mut vk::Pipeline) {
        self.current_gargabe_list.push(GarbageType::GraphicsPipeline(*pipeline));

        *pipeline = vk::Pipeline::null();
    }

    pub fn destroy_descriptor_set_layout(&mut self, layout: &mut vk::DescriptorSetLayout) {
        self.current_gargabe_list.push(GarbageType::DescriptorSetLayout(*layout));

        *layout = vk::DescriptorSetLayout::null();
    }

    /// deallocate the range from staging buffer
    pub fn dealloc_staging_buffer_range(&mut self, range: &mut RangeInfo) {
        self.current_gargabe_list.push(GarbageType::GlobalStagingBufferRange(*range));

        *range = RangeInfo::EMPTY;
    }
}
