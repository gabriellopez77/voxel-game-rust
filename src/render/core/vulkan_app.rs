use std::cell::RefCell;
use std::collections::HashSet;
use std::ffi::CStr;
use std::ptr;
use std::rc::Rc;
use ash::{vk, khr::surface};
use atomic_refcell::{AtomicRef, AtomicRefCell, AtomicRefMut};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use super::GpuBuffer;
use super::gpu_buffer::BufferFlags;
use crate::render::core::ResourcesDestroyer;
use crate::render::core::global_staging_buffer::GlobalStagingBuffer;
use crate::resources::BufferArena;
use crate::resources::buffer_arena::RangeInfo;

use super::swapchain_info::SwapChainInfo;
use super::vkutl;


pub struct VulkanAppReadGuard(AtomicRef<'static, Option<VulkanApp>>);

impl std::ops::Deref for VulkanAppReadGuard {
    type Target = VulkanApp;

    fn deref(&self) -> &VulkanApp {
        // SAFETY: we init before using
        unsafe { self.0.as_ref().unwrap_unchecked() }
    }
}

pub struct VulkanAppWriteGuard(AtomicRefMut<'static, Option<VulkanApp>>);

impl std::ops::DerefMut for VulkanAppWriteGuard {
    fn deref_mut(&mut self) -> &mut VulkanApp {
        // SAFETY: we init before using
        unsafe { self.0.as_mut().unwrap_unchecked() }
    }
}

impl std::ops::Deref for VulkanAppWriteGuard {
    type Target = VulkanApp;

    fn deref(&self) -> &VulkanApp {
        // SAFETY: we init before using
        unsafe { self.0.as_ref().unwrap_unchecked() }
    }
}

static APP_INSTANCE: AtomicRefCell<Option<VulkanApp>> = AtomicRefCell::new(None);

pub fn init(glfw_window: &glfw::PWindow) {
    *APP_INSTANCE.borrow_mut() = Some(VulkanApp::new());

    get_mut().start(glfw_window);
}

pub fn get_mut() -> VulkanAppWriteGuard { VulkanAppWriteGuard(APP_INSTANCE.borrow_mut()) }
pub fn get() -> VulkanAppReadGuard { VulkanAppReadGuard(APP_INSTANCE.borrow()) }


#[derive(Clone, Copy)]
struct BufferDuplicateUpdateInfo {
    pub flags: BufferFlags,
    pub allocated_range: RangeInfo,

    pub buffers: [vk::Buffer; vkutl::FRAMES_COUNT],
    pub mapped_memory: [*mut u8; vkutl::FRAMES_COUNT],
    pub src_offset: [u32; vkutl::FRAMES_COUNT], // addional offset (allocated_range.start + src_offset[self.frame_index])
    pub need_update: [bool; vkutl::FRAMES_COUNT],
    pub used: [bool; vkutl::FRAMES_COUNT],

    pub dst_range: RangeInfo,
}

impl BufferDuplicateUpdateInfo {
    pub fn new(buffer: &GpuBuffer, allocated_range: RangeInfo, buffer_offset: usize, size: usize) -> Self {
        Self {
            flags: buffer.flags,
            allocated_range,

            buffers: buffer.get_all_buffers(),
            mapped_memory: buffer.get_all_mapped_memory(),
            src_offset: [0; vkutl::FRAMES_COUNT],
            need_update: [true; vkutl::FRAMES_COUNT],
            used: [true; vkutl::FRAMES_COUNT],

            dst_range: RangeInfo::new(buffer_offset as u32, size as u32),
        }
    }

    pub fn can_free(&self) -> bool {
        for i in 0..vkutl::FRAMES_COUNT {
            if self.used[i] || self.need_update[i] { return false; }
        }

        return true;
    }
}

#[derive(Default)]
pub struct QueueFamilyIndices {
    pub graphics: Option<u32>,
    pub present: Option<u32>,
    pub transfer: Option<u32>,
}

impl QueueFamilyIndices {
    pub fn is_complete(&self) -> bool {
        self.graphics.is_some() && self.present.is_some() && self.transfer.is_some()
    }
}

pub struct AshInstances {
    pub entry: ash::Entry,
    pub instance: ash::Instance,
    pub surface: surface::Instance,
    pub device: ash::Device,
    pub swapchain: ash::khr::swapchain::Device,
}

impl AshInstances {
    pub fn new() -> Self {
        // SAFETY: init before using
        unsafe {
            Self {
                entry: ash::Entry::load().expect("error to load vulkan library"),
                instance: std::mem::MaybeUninit::uninit().assume_init(),
                surface: std::mem::MaybeUninit::uninit().assume_init(),
                device: std::mem::MaybeUninit::uninit().assume_init(),
                swapchain: std::mem::MaybeUninit::uninit().assume_init(),
            }
        }
    }
}

pub struct VulkanApp {
    pub ash: AshInstances,

    pub swapchain_info: SwapChainInfo,

    pub surface: vk::SurfaceKHR,
    pub physical_device: vk::PhysicalDevice,
    pub render_pass: vk::RenderPass,

    pub graphics_queue: vk::Queue,
    pub present_queue: vk::Queue,
    pub transfer_queue: vk::Queue,

    pub graphics_queue_index: u32,
    pub transfer_queue_index: u32,
    pub present_queue_index: u32,

    pub graphics_command_pool: vk::CommandPool,
    pub transfer_command_pool: vk::CommandPool,

    graphics_command_buffers: [vk::CommandBuffer; vkutl::FRAMES_COUNT],
    transfer_command_buffers: [vk::CommandBuffer; vkutl::FRAMES_COUNT],

    acquire_semaphores: [vk::Semaphore; vkutl::FRAMES_COUNT],
    submit_semaphores: [vk::Semaphore; vkutl::SWAPCHAIN_IMAGES_COUNT],
    frame_fences: [vk::Fence; vkutl::FRAMES_COUNT],
    transfer_semaphores: [vk::Semaphore; vkutl::FRAMES_COUNT],

    pub frame_index: usize,
    image_index: usize,
    frame_count: usize,
    need_recreate_swapchain: bool,

    // vma
    pub vma_allocator: vk_mem::Allocator,

    // resources garbage
    pub resources_destroyer: ResourcesDestroyer,

    // global staging buffer
    global_staging_buffer: Rc<RefCell<GlobalStagingBuffer>>,

    // buffers updates
    updates_list: Vec<BufferDuplicateUpdateInfo>,

    // graphics pipeline barrier
    graphics_pipeline_barrier: Vec<vk::Buffer>,
}

/// SAFETY: it is thread safe because it is accessed only in main thread
unsafe impl Send for VulkanApp{}
unsafe impl Sync for VulkanApp{}

impl VulkanApp {
    pub fn new() -> Self {
        Self {
            ash: AshInstances::new(),

            swapchain_info: SwapChainInfo::new(),

            surface: vk::SurfaceKHR::null(),
            physical_device: vk::PhysicalDevice::null(),
            render_pass: vk::RenderPass::null(),

            graphics_queue: vk::Queue::null(),
            present_queue: vk::Queue::null(),
            transfer_queue: vk::Queue::null(),

            graphics_queue_index: 0,
            transfer_queue_index: 0,
            present_queue_index: 0,

            graphics_command_pool: vk::CommandPool::null(),
            transfer_command_pool: vk::CommandPool::null(),

            graphics_command_buffers: [vk::CommandBuffer::null(); vkutl::FRAMES_COUNT],
            transfer_command_buffers: [vk::CommandBuffer::null(); vkutl::FRAMES_COUNT],

            acquire_semaphores: [vk::Semaphore::null(); vkutl::FRAMES_COUNT],
            submit_semaphores: [vk::Semaphore::null(); vkutl::SWAPCHAIN_IMAGES_COUNT],
            frame_fences: [vk::Fence::null(); vkutl::FRAMES_COUNT],
            transfer_semaphores: [vk::Semaphore::null(); vkutl::FRAMES_COUNT],

            frame_index: 0,
            image_index: 0,
            frame_count: 0,
            need_recreate_swapchain: false,

            vma_allocator: unsafe { std::mem::zeroed() }, // SAFETY: we init before using

            resources_destroyer: ResourcesDestroyer::new(),

            global_staging_buffer: Rc::new(RefCell::new(GlobalStagingBuffer::new(BufferArena::MB * 1))),

            updates_list: Vec::new(),

            graphics_pipeline_barrier: Vec::new(),
        }
    }

    pub fn resize_buffer_preserve_content(&mut self, buffer: &mut GpuBuffer, new_size: usize) {
        debug_assert!(!buffer.flags.contains(BufferFlags::ONCE), "invalid buffer");

        let usage = buffer.usage;
        let flags = buffer.flags;

        let mut new_buffer = GpuBuffer::new();
        new_buffer.create(self, new_size, ptr::null(), usage, flags);

        for i in 0..vkutl::FRAMES_COUNT {
            if flags.contains(BufferFlags::VRAM) {
                if buffer.size == 0 { continue }

                vkutl::copy_buffer_async(self,
                    buffer.get_buffer(self.frame_index),
                    new_buffer.get_buffer(i),
                    buffer.size,
                    0,
                    0
                );

                // create a barrier to guarantee that the copy has be successfully
                let barrier = vk::BufferMemoryBarrier::default()
                    .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                    .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                    .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                    .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                    .buffer(new_buffer.get_buffer(i))
                    .size(buffer.size as u64);

                unsafe {
                    self.ash.device.cmd_pipeline_barrier(self.get_transfer_cmd(),
                        vk::PipelineStageFlags::TRANSFER,
                        vk::PipelineStageFlags::TRANSFER,
                        vk::DependencyFlags::empty(),
                        &[],
                        &[barrier],
                        &[]
                    );
                }
            }
            else {
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        buffer.get_mapped_memory(self.frame_index),
                        new_buffer.get_mapped_memory(i),
                        buffer.size as usize
                    );
                }
            }
        }

        // update info for update the new buffer instead old
        for info in &mut self.updates_list {
            if info.buffers[0] != buffer.get_buffer(0) { continue }

            info.need_update = [true; vkutl::FRAMES_COUNT];
            info.used = [true; vkutl::FRAMES_COUNT];
            info.buffers = new_buffer.get_all_buffers();
            info.mapped_memory = new_buffer.get_all_mapped_memory();
        }

        buffer.destroy(self);
        *buffer = new_buffer;
    }

    pub fn update_buffer(&mut self, buffer: &GpuBuffer, data: *const u8, offset: usize, size: usize) {
        debug_assert!(buffer.flags.contains(BufferFlags::RARE_UPDATE), "invalid buffer");
        assert!(size > 0, "invalid buffer size");

        let allocated_range = self.alloc_staging_buffer_range(size);
        self.copy_data_to_staging_buffer(allocated_range, 0, size, data);


        let info = BufferDuplicateUpdateInfo::new(buffer, allocated_range, offset, size);

        // check if the new update overlaps any old update in same buffer
        for i in (0..self.updates_list.len()).rev() {
            let mut update_info = self.updates_list[i];

            let old_range = update_info.dst_range;
            let new_range = info.dst_range;

            if update_info.buffers[0] != info.buffers[0] { continue }
            if !update_info.need_update[self.frame_index] { continue }
            if !(new_range.end() >= old_range.start && new_range.start <= old_range.end()) { continue }

            // the old range is equal to new range, old update is unnecessary
            if new_range.start == old_range.start && new_range.len == old_range.len {
                update_info.need_update[self.frame_index] = false;
                //println!("1");
            }
            // the old range is completely within the new range, old update is unnecessary
            else if old_range.start >= new_range.start && old_range.end() <= new_range.end() {
                update_info.need_update[self.frame_index] = false;
                //println!("2");
            }
            // the new range starts before old range.end(),
            // then we change the old range len to ends before new_range.start
            else if new_range.start > old_range.start && new_range.end() >= old_range.end() {
                update_info.dst_range.len = new_range.start - old_range.start;
                //println!("3");
            }
            // the new range start before old_range.start and ends before old_range.end(),
            // then we change the old_range.start to new_range.end() and update his len
            else if new_range.start <= old_range.start && new_range.end() <= old_range.end() {
                let src_offset = new_range.end() - old_range.start;

                update_info.dst_range = RangeInfo::new(new_range.end(), old_range.end() - new_range.end());
                update_info.src_offset[self.frame_index] = src_offset;

                //println!("4");
            }
            // the new range is completely within the old range,
            // then we divide the old range in two new ranges: left and right
            else if new_range.start > old_range.start && new_range.end() < old_range.end() {
                // updates the left range only change the len
                update_info.dst_range.len = new_range.start - old_range.start;

                // create the right range
                let right_range = RangeInfo::new(new_range.end(), old_range.end() - new_range.end());

                // alloc a new range for it
                // copy the data of old update to allocated range
                let right_allocated_range = self.alloc_staging_buffer_range(size);
                self.global_staging_buffer.borrow_mut().copy_self(
                    &self.vma_allocator,
                    new_range.end(),
                    right_allocated_range.start,
                    right_range.len
                );

                // this update is nost necessary for previous frame,
                // then we clone the update_info because it contains previous frame infos (buffers, mapped memory, used, need update)
                let mut right_info: BufferDuplicateUpdateInfo = update_info.clone();
                right_info.allocated_range = right_allocated_range;
                right_info.src_offset = [0; vkutl::FRAMES_COUNT];
                right_info.dst_range = right_range;
                right_info.need_update[self.frame_index] = true;

                self.updates_list.push(right_info);
                println!("5");
            }
            else { panic!("invalid range!") }

            self.updates_list[i] = update_info;
        }

        self.updates_list.push(info);
    }

    /// allocate an range in staging buffer
    pub fn alloc_staging_buffer_range(&mut self, size: usize) -> RangeInfo {
        self.global_staging_buffer.clone().borrow_mut().allocate(self, size as u32)
    }


    pub fn copy_data_to_staging_buffer(&self, range: RangeInfo, offset: usize, size: usize, data: *const u8) {
        self.global_staging_buffer.borrow_mut().copy_data(
            &self.vma_allocator,
            range,
            offset as u32,
            size as u32,
            data
        );
    }

    pub fn copy_stagin_buffer_async(&self,
        range: RangeInfo,
        size: usize,
        dst_buffer: vk::Buffer,
        src_offset: usize,
        dst_offset: usize,
    ) {
        self.global_staging_buffer.borrow().copy_to_buffer_async(self,
            dst_buffer,
            size as u32,
            (range.start as usize + src_offset) as u32,
            dst_offset as u32
        );
    }

    pub fn get_staging_buffer_used_mb(&self) -> f32 { self.global_staging_buffer.borrow().get_used_mb() }
    pub fn get_staging_buffer_capacity_mb(&self) -> f32 { self.global_staging_buffer.borrow().get_capacity_mb() }

    pub fn get_graphics_cmd(&self) -> vk::CommandBuffer { self.graphics_command_buffers[self.frame_index] }
    pub fn get_transfer_cmd(&self) -> vk::CommandBuffer { self.transfer_command_buffers[self.frame_index] }

    pub fn add_buffer_transfer_ownership(&mut self, buffer: vk::Buffer) {
        self.graphics_pipeline_barrier.push(buffer);
    }

    pub fn destroy_buffer(&mut self,
        buffers: &mut [vk::Buffer; vkutl::FRAMES_COUNT],
        allocations: &mut [vk_mem::Allocation; vkutl::FRAMES_COUNT],
        mapped_memories: &mut [*mut u8; vkutl::FRAMES_COUNT]
    ) {
        // buffers that will be destroyed cant be updated
        for update_info in &mut self.updates_list {
            if update_info.buffers[0] == buffers[0] {
                for i in 0..vkutl::FRAMES_COUNT {
                    update_info.need_update[i] = false;
                }
            }
        }

        self.resources_destroyer.push_buffer(buffers, allocations, mapped_memories);
    }

    pub fn start(&mut self, glfw_window: &glfw::PWindow) {
        self.create_instance(); // init ash_instance
        self.ash.surface = surface::Instance::new(&self.ash.entry, &self.ash.instance);
        self.create_surface(&glfw_window);

        self.pick_physical_device();
        self.create_logical_device(); // init ash_device
        self.ash.swapchain = ash::khr::swapchain::Device::new(&self.ash.instance, &self.ash.device);


        let indices = self.find_queue_families(self.physical_device);
        self.graphics_queue_index = indices.graphics.unwrap();
        self.transfer_queue_index = indices.transfer.unwrap();
        self.present_queue_index = indices.present.unwrap();


        let mut allocator_info = vk_mem::AllocatorCreateInfo::new(&self.ash.instance, &self.ash.device, self.physical_device);
        allocator_info.flags = vk_mem::AllocatorCreateFlags::EXTERNALLY_SYNCHRONIZED | vk_mem::AllocatorCreateFlags::BUFFER_DEVICE_ADDRESS;

        self.vma_allocator = unsafe { vk_mem::Allocator::new(allocator_info).expect("error to init vma allocator") };


        let (width, height) = glfw_window.get_framebuffer_size();
        self.swapchain_info.create(width, height, &self.ash, self.surface, self.physical_device, &self.vma_allocator);

        self.create_render_pass();
        self.swapchain_info.create_framebuffers(&self.ash, self.render_pass);
        self.create_command_pool();
        self.create_command_buffers();
        self.create_sync_objects();

        self.global_staging_buffer.clone().borrow_mut().start(self);
    }

    pub fn cleanup(&mut self) {
        self.wait_idle(false);

        self.global_staging_buffer.clone().borrow_mut().destroy(self);

        self.resources_destroyer.destroy_current_list(&self.ash,
            &self.vma_allocator,
            &mut self.global_staging_buffer.borrow_mut()
        );

        self.swapchain_info.destroy(&self.ash, &self.vma_allocator);
    }

    pub fn resize(&mut self, mut width: i32, mut height: i32, glfw_instance: &mut glfw::Glfw, glfw_window: &glfw::PWindow) {
        // avoid create a framebuffer with 0 as size
        while width == 0 || height == 0 {
            (width, height) = glfw_window.get_framebuffer_size();
            glfw_instance.wait_events();
        }

        self.need_recreate_swapchain = true;
    }

    fn wait_idle(&mut self, destroy_resources: bool) {
        unsafe { self.ash.device.device_wait_idle().expect("failed to wait idle!"); }

        if !destroy_resources {
            return
        }

        // none of the buffers are being used by the other frames

        for info in &mut self.updates_list {
            info.used = [false; vkutl::FRAMES_COUNT];
        }

        self.resources_destroyer.destroy_current_list(&self.ash,
            &self.vma_allocator,
            &mut self.global_staging_buffer.borrow_mut()
        );
    }

    fn create_instance(&mut self) {
        let app_info = vk::ApplicationInfo::default()
            .application_name(c"Vulkan App")
            .engine_name(c"No Engine")
            .api_version(vk::API_VERSION_1_3);


        // configure required extensions
        let mut required_extensions: Vec<*const std::ffi::c_char> = Vec::new();

        let mut glfw_extensions_count: u32 = 0;
        let glfw_extensions = unsafe {
            glfw::ffi::glfwGetRequiredInstanceExtensions(&mut glfw_extensions_count)
        };

        if !glfw_extensions.is_null() {
            for i in 0..glfw_extensions_count {
                required_extensions.push(unsafe { *glfw_extensions.offset(i as isize) });
            }
        }

        if vkutl::VALIDATION_LAYERS_ENABLED {
            required_extensions.push(vk::EXT_DEBUG_UTILS_NAME.as_ptr())
        }

        // create vk instance
        let mut create_info = vk::InstanceCreateInfo::default();
        create_info.p_application_info = &app_info;
        create_info.pp_enabled_extension_names = required_extensions.as_ptr();
        create_info.enabled_extension_count = required_extensions.len() as u32;

        if vkutl::VALIDATION_LAYERS_ENABLED {
            create_info.pp_enabled_layer_names = vkutl::VALIDATE_LAYER_NAMES.as_ptr();
            create_info.enabled_layer_count = vkutl::VALIDATE_LAYER_NAMES.len() as u32;
        }


        self.ash.instance = unsafe {
            self.ash.entry.create_instance(&create_info, None).expect("Failed to create Vulkan instance!")
        };
    }

    fn create_surface(&mut self, glfw_window: &glfw::Window)  {
        unsafe {
            self.surface = ash_window::create_surface(
                &self.ash.entry,
                &self.ash.instance,
                glfw_window.display_handle().unwrap().as_raw(),
                glfw_window.window_handle().unwrap().as_raw(),
                None
            ).expect("Failed to create window surface!");
        }
    }

    fn pick_physical_device(&mut self) {
        let is_suitable = |physical_device: vk::PhysicalDevice| -> bool  {
            // get physical device supported extensions
            let supported_extensions = unsafe {
                self.ash.instance.enumerate_device_extension_properties(physical_device).unwrap()
            };

            // check if device supports the required extensions by this app
            for extension in vkutl::REQUIRED_DEVICE_EXTENSIONS {
                let mut supported = false;

                for properties in &supported_extensions {
                    if unsafe { CStr::from_ptr(extension) == CStr::from_ptr(properties.extension_name.as_ptr()) } {
                        supported = true;
                    }
                }

                if !supported { return false }
            }

            let indices = self.find_queue_families(physical_device);

            // all requiered extensions is supported, then, check if swap chain support is adequate
            return indices.is_complete() && SwapChainInfo::is_adequade(&self.ash, self.surface, physical_device)
        };



        // get all physical devices
        let physical_devices =  unsafe {
            self.ash.instance.enumerate_physical_devices().expect("Failed to find GPUs with Vulkan support!")
        };

        // check each device for suitability and choice the first one that is suitable
        for device in physical_devices {
            if is_suitable(device) {
                self.physical_device = device;
                return;
            }
        }

        panic!("Failed to find a suitable GPU!");
    }

    fn find_queue_families(&self, physical_device: vk::PhysicalDevice) -> QueueFamilyIndices {
        // get all queue family support for that physical device
        let queues = unsafe {
            self.ash.instance.get_physical_device_queue_family_properties(physical_device)
        };

        let mut indices = QueueFamilyIndices::default();

        // try to get graphics queue
        for i in 0..queues.len() {
            if queues[i].queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                indices.graphics = Some(i as u32);
                break;
            }
        }

        // graphics queue is necessary
        debug_assert!(indices.graphics.is_some());

        // try to get present queue support that are not graphics queue
        for index in 0..queues.len() {
            if queues[index].queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                // check if queue supports present
                let support = unsafe {
                    self.ash.surface.get_physical_device_surface_support(physical_device, index as u32, self.surface).unwrap()
                };

                if support {
                    indices.present = Some(index as u32);
                    break;
                }
            }
        }

        // try to get transfer queue that are not graphics queue
        for index in 0..queues.len() {
            let flags = queues[index].queue_flags;

            if flags.contains(vk::QueueFlags::TRANSFER) && !flags.contains(vk::QueueFlags::GRAPHICS) {
                indices.transfer = Some(index as u32);
                break;
            }
        }

        // graphics queue always supports transfer
        if indices.transfer.is_none() { indices.transfer = indices.graphics }

        // graphics queue always supports present
        if indices.present.is_none() { indices.present = indices.graphics }

        return indices;
    }

    fn create_logical_device(&mut self) {
        // features
        let mut features13 = vk::PhysicalDeviceVulkan13Features::default();
        features13.synchronization2 = vk::TRUE;

        let mut features12 = vk::PhysicalDeviceVulkan12Features::default();
        features12.p_next = &mut features13 as *mut _ as _;
        features12.descriptor_binding_partially_bound = vk::TRUE;
        features12.runtime_descriptor_array = vk::TRUE;
        features12.shader_sampled_image_array_non_uniform_indexing = vk::TRUE;
        features12.buffer_device_address = vk::TRUE;
        features12.descriptor_binding_sampled_image_update_after_bind = vk::TRUE;

        let mut features11 = vk::PhysicalDeviceVulkan11Features::default();
        features11.p_next = &mut features12 as *mut _ as _;
        features11.shader_draw_parameters = vk::TRUE;

        let mut features = vk::PhysicalDeviceFeatures::default();
        features.wide_lines = vk::TRUE;
        features.multi_draw_indirect = vk::TRUE;

        // get queue families indices supported by physical device
        let indices = self.find_queue_families(self.physical_device);

        const QUEUE_PRIORITY: [f32; 1] = [1.0];

        // used a HashSet because graphics, present and transfer can have the same index
        let queue_families = HashSet::<u32>::from([
            indices.graphics.unwrap(),
            indices.transfer.unwrap(),
            indices.present.unwrap()
        ]);

        let mut queue_create_infos: Vec<vk::DeviceQueueCreateInfo> = Vec::with_capacity(queue_families.len());

        for queue_family_index in queue_families {
            let create_info = vk::DeviceQueueCreateInfo::default()
                .queue_family_index(queue_family_index)
                .queue_priorities(&QUEUE_PRIORITY);

            queue_create_infos.push(create_info);
        }

        let mut create_info = vk::DeviceCreateInfo::default();
        create_info.p_queue_create_infos = queue_create_infos.as_ptr();
        create_info.queue_create_info_count = queue_create_infos.len() as u32;
        create_info.pp_enabled_extension_names = vkutl::REQUIRED_DEVICE_EXTENSIONS.as_ptr();
        create_info.enabled_extension_count = vkutl::REQUIRED_DEVICE_EXTENSIONS.len() as u32;
        create_info.p_next = &mut features11 as *mut _ as _;
        create_info.p_enabled_features = &features;

        self.ash.device = unsafe {
            self.ash.instance.create_device(self.physical_device, &create_info, None).expect("Failed to create logical device!")
        };

        // get queues handler
        self.graphics_queue = unsafe { self.ash.device.get_device_queue(indices.graphics.unwrap(), 0) };
        self.present_queue = unsafe { self.ash.device.get_device_queue(indices.present.unwrap(), 0) };
        self.transfer_queue = unsafe { self.ash.device.get_device_queue(indices.transfer.unwrap(), 0) };
    }

    fn create_render_pass(&mut self) {
        let dependency = [
            vk::SubpassDependency::default()
                .src_subpass(vk::SUBPASS_EXTERNAL)
                .dst_subpass(0)
                .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS)
                .src_access_mask(vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE)
                .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT | vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS)
                .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE)
        ];

        let attachments = [
            // color
            vk::AttachmentDescription::default()
                .format(self.swapchain_info.surface_format.format)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::DONT_CARE)
                .store_op(vk::AttachmentStoreOp::STORE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::PRESENT_SRC_KHR),

            // depth
            vk::AttachmentDescription::default()
                .format(vk::Format::D32_SFLOAT)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL)
        ];

        let color_attachment_ref = [
            vk::AttachmentReference::default()
                .attachment(0)
                .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
        ];

        let depth_attachment_ref = vk::AttachmentReference::default()
            .attachment(1)
            .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);

        let subpass = [
            vk::SubpassDescription::default()
                .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
                .color_attachments(&color_attachment_ref)
                .depth_stencil_attachment(&depth_attachment_ref)
        ];


        let render_pass_info = vk::RenderPassCreateInfo::default()
            .attachments(&attachments)
            .subpasses(&subpass)
            .dependencies(&dependency);


        self.render_pass = unsafe {
            self.ash.device.create_render_pass(&render_pass_info, None).expect("Failed to create render pass!")
        };
    }

    fn create_command_pool(&mut self) {
        let graphics_pool_info = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
            .queue_family_index(self.graphics_queue_index);

        self.graphics_command_pool = unsafe {
            self.ash.device.create_command_pool(&graphics_pool_info, None).expect("Failed to create command pool!")
        };

        let transfer_pool_info = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
            .queue_family_index(self.transfer_queue_index);

        self.transfer_command_pool = unsafe {
            self.ash.device.create_command_pool(&transfer_pool_info, None).expect("Failed to create command pool!")
        };
    }

    fn create_command_buffers(&mut self) {
        let graphics_alloc_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(self.graphics_command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(vkutl::FRAMES_COUNT as u32);

        let grahics_command_buffers = unsafe {
            self.ash.device.allocate_command_buffers(&graphics_alloc_info).expect("Failed to allocate command buffers!")
        };

        for i in 0..vkutl::FRAMES_COUNT {
            self.graphics_command_buffers[i] = grahics_command_buffers[i];
        }


        let transfer_alloc_info = vk::CommandBufferAllocateInfo::default()
            .command_pool(self.transfer_command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(vkutl::FRAMES_COUNT as u32);

        let transfer_command_buffers = unsafe {
            self.ash.device.allocate_command_buffers(&transfer_alloc_info).expect("Failed to allocate command buffers!")
        };

        for i in 0..vkutl::FRAMES_COUNT {
            self.transfer_command_buffers[i] = transfer_command_buffers[i];
        }
    }

    fn create_sync_objects(&mut self) {
        let semaphore_info = vk::SemaphoreCreateInfo::default();

        let fence_info = vk::FenceCreateInfo::default()
            .flags(vk::FenceCreateFlags::SIGNALED);

        unsafe {
            for i in 0..vkutl::FRAMES_COUNT {
                self.acquire_semaphores[i] = self.ash.device.create_semaphore(&semaphore_info, None).expect("Failed to create semaphore!");
                self.frame_fences[i] = self.ash.device.create_fence(&fence_info, None).expect("Failed to create fence!");
                self.transfer_semaphores[i] = self.ash.device.create_semaphore(&semaphore_info, None).expect("Failed to create semaphore!");
            }

            for semaphore in &mut self.submit_semaphores {
                *semaphore = self.ash.device.create_semaphore(&semaphore_info, None).expect("Failed to create semaphore!")
            }
        }
    }

    pub fn begin_frame(&mut self, glfw_window: &glfw::PWindow) {
        // recreate swapchain
        if self.need_recreate_swapchain {
            self.need_recreate_swapchain = false;

            self.wait_idle(true);

            let (width, height) = glfw_window.get_framebuffer_size();

            self.swapchain_info.destroy(&self.ash, &self.vma_allocator);
            self.swapchain_info.create(width, height, &self.ash, self.surface, self.physical_device, &self.vma_allocator);
            self.swapchain_info.create_framebuffers(&self.ash, self.render_pass);
        }

        // wait for previous frame and reset fence state
        unsafe {
            self.ash.device.wait_for_fences(&[self.frame_fences[self.frame_index]], true, u64::MAX).unwrap();
            self.ash.device.reset_fences(&[self.frame_fences[self.frame_index]]).expect("failed to reset fence!");

            // get next image from swapChain
            self.image_index = self.ash.swapchain.acquire_next_image(
                self.swapchain_info.swapchain,
                u64::MAX,
                self.acquire_semaphores[self.frame_index],
                vk::Fence::null()
            ).unwrap().0 as usize;
        };

        // process garbage
        self.resources_destroyer.begin_frame(
            self.frame_count,
            &self.ash,
            &self.vma_allocator,
            &mut self.global_staging_buffer.borrow_mut()
        );

        for i in (0..self.updates_list.len()).rev() {
            let update_info = &mut self.updates_list[i];

            if update_info.can_free() {
                let mut range = update_info.allocated_range;
                update_info.allocated_range = RangeInfo::EMPTY;
                self.resources_destroyer.dealloc_staging_buffer_range(&mut range);

                self.updates_list.swap_remove(i);
            }
            else {
                // the fences ensure that copies finished
                update_info.used[self.frame_index] = false;
            }
        }


        let graphics_command_buffer = self.graphics_command_buffers[self.frame_index];
        let transfer_command_buffer = self.transfer_command_buffers[self.frame_index];

        unsafe {
            let begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

            self.ash.device.reset_command_buffer(graphics_command_buffer, vk::CommandBufferResetFlags::empty()).expect("failed to reset command buffer!");
            self.ash.device.begin_command_buffer(graphics_command_buffer, &begin_info).expect("Failed to begin recording command buffer!");

            self.ash.device.reset_command_buffer(transfer_command_buffer, vk::CommandBufferResetFlags::empty()).expect("failed to reset command buffer!");
            self.ash.device.begin_command_buffer(transfer_command_buffer, &begin_info).expect("Failed to begin recording command buffer!");
        };
    }

    pub fn render_pass_begin(&mut self) {
        let graphics_cmd = self.get_graphics_cmd();

        for buffer in &self.graphics_pipeline_barrier {
            let acquire_barrier = vk::BufferMemoryBarrier::default()
                .dst_access_mask(vk::AccessFlags::VERTEX_ATTRIBUTE_READ)
                .src_queue_family_index(self.transfer_queue_index)
                .dst_queue_family_index(self.graphics_queue_index)
                .buffer(*buffer)
                .size(vk::WHOLE_SIZE);

            unsafe {
                self.ash.device.cmd_pipeline_barrier(graphics_cmd,
                    vk::PipelineStageFlags::TOP_OF_PIPE,
                    vk::PipelineStageFlags::VERTEX_INPUT,
                    vk::DependencyFlags::empty(),
                    &[],
                    &[acquire_barrier],
                    &[]
                );
            }
        }

        self.graphics_pipeline_barrier.clear();

        let graphics_command_buffer = self.graphics_command_buffers[self.frame_index];

        // begin render pass
        const CLEAR_VALUES: [vk::ClearValue; 2] = [
            vk::ClearValue { color: vk::ClearColorValue { float32: [0.3, 0.5, 1.0, 1.0] } },
            vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 } },
        ];

        let render_pass_info = vk::RenderPassBeginInfo::default()
            .render_pass(self.render_pass)
            .framebuffer(self.swapchain_info.framebuffers[self.image_index])
            .render_area(vk::Rect2D{ offset: vk::Offset2D::default(), extent: self.swapchain_info.extent })
            .clear_values(&CLEAR_VALUES);

        unsafe {
            self.ash.device.cmd_begin_render_pass(graphics_command_buffer, &render_pass_info, vk::SubpassContents::INLINE);
        }

        let extent = self.swapchain_info.extent;

        // set dynamic states
        let scissor = vk::Rect2D::default()
            .extent(extent);

        let viewport = vk::Viewport::default()
            .y(extent.height as f32)
            .width(extent.width as f32)
            .height(-(extent.height as f32))
            .max_depth(1.0);

        unsafe {
            self.ash.device.cmd_set_viewport(graphics_command_buffer, 0, &[viewport]);
            self.ash.device.cmd_set_scissor(graphics_command_buffer, 0, &[scissor]);
        };
    }

    pub fn end_frame(&mut self) {
        unsafe {self.ash.device.cmd_end_render_pass(self.graphics_command_buffers[self.frame_index]) };

        self.resources_destroyer.end_frame(self.frame_count);

        // updates buffers
        for i in (0..self.updates_list.len()).rev() {
            if !self.updates_list[i].need_update[self.frame_index] { continue }

            self.updates_list[i].need_update[self.frame_index] = false;
            self.updates_list[i].used[self.frame_index] = true;

            let info = &self.updates_list[i];

            if info.dst_range.len == 0 { continue }

            if info.flags.contains(BufferFlags::VRAM) {
                self.copy_stagin_buffer_async(
                    info.allocated_range,
                    info.dst_range.len as usize,
                    info.buffers[self.frame_index],
                    info.src_offset[self.frame_index] as usize,
                    info.dst_range.start as usize
                );
            }
            else {
                self.global_staging_buffer.borrow().copy_to_memory(
                    info.allocated_range.start + info.src_offset[self.frame_index],
                    info.dst_range.start,
                    info.dst_range.len,
                    info.mapped_memory[self.frame_index]
                );
            }
        }



        let graphics_cmd = self.graphics_command_buffers[self.frame_index];
        let transfer_cmd = self.transfer_command_buffers[self.frame_index];

        let graphics_signal_semaphore = [ self.submit_semaphores[self.image_index] ];


        unsafe {
            self.ash.device.end_command_buffer(graphics_cmd).expect("Failed to record graphics command buffer!");
            self.ash.device.end_command_buffer(transfer_cmd).expect("Failed to record transfer command buffer!");

            self.submit_queue(transfer_cmd,
                self.transfer_queue,
                &[],
                &[],
                &[vk::PipelineStageFlags2::TRANSFER],
                &[self.transfer_semaphores[self.frame_index]],
                vk::Fence::null()
            );

            self.submit_queue(graphics_cmd,
                self.graphics_queue,
                &[vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags2::TRANSFER],
                &[self.acquire_semaphores[self.frame_index], self.transfer_semaphores[self.frame_index]],
                &[vk::PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT],
                &graphics_signal_semaphore,
                self.frame_fences[self.frame_index]
            );


            let swapchain = [ self.swapchain_info.swapchain ];
            let image_index = [ self.image_index as u32 ];

            let present_info = vk::PresentInfoKHR::default()
                .wait_semaphores(&graphics_signal_semaphore)
                .swapchains(&swapchain)
                .image_indices(&image_index);


            self.ash.swapchain.queue_present(self.present_queue, &present_info).expect("failed to present image");
        }

        // advance to the next frame
        self.frame_index = (self.frame_index + 1) % vkutl::FRAMES_COUNT;
        self.frame_count += 1;
    }

    fn submit_queue(&self,
        cmd: vk::CommandBuffer,
        queue: vk::Queue,
        wait_stages: &[vk::PipelineStageFlags2],
        wait_semaphores: &[vk::Semaphore],
        signal_stages: &[vk::PipelineStageFlags2],
        signal_semaphores: &[vk::Semaphore],
        fence: vk::Fence,
    ) {
        const MAX_SEMAPHORES_COUNT: usize = 2;

        debug_assert!(wait_stages.len() == wait_semaphores.len() && signal_stages.len() == signal_semaphores.len(), "invalid arguments!");
        debug_assert!(wait_semaphores.len() <= MAX_SEMAPHORES_COUNT, "invalid wait semaphores count!");
        debug_assert!(signal_semaphores.len() <= MAX_SEMAPHORES_COUNT, "invalid signal semaphores count!");

        let mut wait_semaphores_infos = [vk::SemaphoreSubmitInfo::default(); MAX_SEMAPHORES_COUNT];
        let mut signal_semaphores_infos = [vk::SemaphoreSubmitInfo::default(); MAX_SEMAPHORES_COUNT];

        for i in 0..wait_semaphores.len() {
            wait_semaphores_infos[i] = vk::SemaphoreSubmitInfo::default()
                .semaphore(wait_semaphores[i])
                .stage_mask(wait_stages[i])
        }

        for i in 0..signal_semaphores.len() {
            signal_semaphores_infos[i] = vk::SemaphoreSubmitInfo::default()
                .semaphore(signal_semaphores[i])
                .stage_mask(signal_stages[i])
        }

        let command_buffer_submit_info = [
            vk::CommandBufferSubmitInfo::default()
                .command_buffer(cmd)
        ];

        let submit_info = vk::SubmitInfo2::default()
            .command_buffer_infos(&command_buffer_submit_info)
            .wait_semaphore_infos(&wait_semaphores_infos[0..wait_semaphores.len()])
            .signal_semaphore_infos(&signal_semaphores_infos[0..signal_semaphores.len()]);

        unsafe {
            self.ash.device.queue_submit2(queue, &[submit_info], fence).expect("Failed to submit command buffer!");
        }
    }
}
