use ash::vk;

use crate::render::core::vkutl;

pub enum DrawType {
    Indirect(u32),
    Default(u32, u32),
}

pub struct DrawInfo {
    pub pipeline: vk::Pipeline,

    pub buffers: [vk::Buffer; vkutl::MAX_VERTEX_BINDING_COUNT],
    pub index_buffer: vk::Buffer,

    pub draw_type: DrawType,

    pub push_constant_idx: i32,
}

impl Ord for DrawInfo {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        return self.pipeline.cmp(&other.pipeline)


        //if self.pipeline_layout != other.pipeline_layout {
        //}

        //if self.vertices_buffer[0] != other.vertices_buffer[0] ||
        //   self.vertices_buffer[1] != other.vertices_buffer[1] {
        //    return self.vertices_buffer.cmp(&other.vertices_buffer)
        //}

        //return self.index_buffer.cmp(&other.index_buffer)
    }
}

impl PartialOrd for DrawInfo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for DrawInfo {
    fn eq(&self, other: &Self) -> bool {
        self.pipeline == other.pipeline && self.buffers == other.buffers
    }
}

impl Eq for DrawInfo {}
