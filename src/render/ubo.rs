use ash::vk;

use super::core::{vulkan_app, raw_buffer::BufferFlags, RawBuffer};

pub struct Ubo<T: Default> {
    pub data: T,

    pub buffer: RawBuffer,
}

impl<T: Default> Ubo<T> {
    pub fn new() -> Self {
        Self {
            data: T::default(),

            buffer: RawBuffer::new(),
        }
    }

    pub fn create(&mut self, flags: BufferFlags) {
        self.buffer.create(&mut vulkan_app::get_mut(), size_of::<T>(), std::ptr::null(), vk::BufferUsageFlags::UNIFORM_BUFFER, flags);
    }

    pub fn destroy(&mut self) {
        self.buffer.destroy(&mut vulkan_app::get_mut());
    }

    pub fn flush_all_data(&mut self) {
        let ptr: *const T = &self.data;
        self.buffer.update(&mut vulkan_app::get_mut(), size_of::<T>(), 0, ptr as _);
    }
}
