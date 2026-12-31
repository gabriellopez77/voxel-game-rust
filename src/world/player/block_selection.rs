use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    math::Vec3, render::{
        GlobalRenderer, Material, Mesh,
        core::gpu_buffer::BufferFlags,
        vertices_data::{OUTLINE_CUBE_INDICES, OUTLINE_CUBE_VERTICES},
    },
    world::player::RaycastingResult,
};


pub struct BlockSelection {
    renderer: Option<(Mesh, Rc<RefCell<Material>>)>,

    position: Vec3,
    size: Vec3,

    visible: bool,
}

impl BlockSelection {
    pub fn new() -> Self {
        Self {
            renderer: None,

            position: Vec3::ZERO,
            size: Vec3::ZERO,

            visible: false,
        }
    }

    pub fn start(&mut self, global_renderer: &mut GlobalRenderer) {
        let (mut mesh, material) = global_renderer.create_mesh_and_get_material("blockSelection");
        mesh.set(&OUTLINE_CUBE_VERTICES, &OUTLINE_CUBE_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);

        self.renderer = Some((mesh, material));
    }

    pub fn tick(&mut self, result: &Option<RaycastingResult>) {
        self.visible = false;

        if let Some(result) = result {
            self.visible = true;

            self.position = result.block_selection_box.get_min();
            self.size = result.block_selection_box.get_size();
        }
    }

    pub fn draw(&mut self, global_renderer: &mut GlobalRenderer) {
        if !self.visible { return }

        let renderer = self.renderer.as_mut ().unwrap();
        global_renderer.set_push_constant(&self.position);
        global_renderer.set_push_constant(&self.size);
        global_renderer.draw(&renderer.0, &mut renderer.1.borrow_mut());

    }
}
