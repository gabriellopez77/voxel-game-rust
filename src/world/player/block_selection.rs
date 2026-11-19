use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    math::{Vec4},
    render::{
        GlobalRenderer,
        Material,
        Mesh,
        vertices_data::{OUTLINE_CUBE_VERTICES, OUTLINE_CUBE_INDICES},
        core::raw_buffer::BufferFlags,
    },
    world::player::RaycastingResult,
};


pub struct BlockSelection {
    renderer: Option<(Mesh, Rc<RefCell<Material>>)>,

    position: Vec4,
    size: Vec4,

    visible: bool,
}

impl BlockSelection {
    pub fn new() -> Self {
        Self {
            renderer: None,

            position: Vec4::ZERO,
            size: Vec4::ZERO,

            visible: false,
        }
    }

    pub fn start(&mut self, global_renderer: &mut GlobalRenderer) {
        let (mut mesh, material) = global_renderer.create_mesh_and_get_material("blockSelection");
        mesh.set(&OUTLINE_CUBE_VERTICES, &OUTLINE_CUBE_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);

        self.renderer = Some((mesh, material));
    }

    pub fn update(&mut self, result: &Option<RaycastingResult>) {
        if let Some(result) = result {
            self.position = Vec4::from3(result.block_selection_box.get_min(), 0.0);
            self.size = Vec4::from3(result.block_selection_box.get_size(), 0.0);
            self.visible = true;
        }
        else {
            self.visible = false;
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
