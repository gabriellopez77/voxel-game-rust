use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    math::{Color3b, Vec2}, render::{
        GlobalRenderer, Material, Mesh, core::gpu_buffer::{BufferFlags, BufferResizeMode}, vertices_data::{
            SPRITES_INDICES, SPRITES_VERTICES, SpritesVertices, TextVertices,
        }
    }, resources::FontInfo, ui::tools::{Sprite, Text, UiElement, text::TextInfos}
};


pub struct UiRenderer {
    sprites_instance_data: Vec<SpritesVertices>,
    text_instance_data: Vec<TextVertices>,

    sprites_renderer: Option<(Mesh, Rc<RefCell<Material>>)>,
    text_renderer: Option<(Mesh, Rc<RefCell<Material>>)>,
}

impl UiRenderer {
    pub fn new() -> Self {
        Self {
            sprites_instance_data: Vec::new(),
            text_instance_data: Vec::new(),

            sprites_renderer: None,
            text_renderer: None,
        }
    }

    pub fn start(&mut self, global_renderer: &mut GlobalRenderer) {
        let (mut mesh, material) = global_renderer.create_mesh_and_get_material("ui/sprites");
        mesh.set(&SPRITES_VERTICES, &SPRITES_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);
        mesh.create_instance_buffer(size_of::<SpritesVertices>() * 64, None, BufferFlags::RAM);
        self.sprites_renderer = Some((mesh, material));

        let (mut mesh, material) = global_renderer.create_mesh_and_get_material("ui/text");
        mesh.set(&SPRITES_VERTICES, &SPRITES_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);
        mesh.create_instance_buffer(size_of::<TextVertices>() * 64, None, BufferFlags::RAM);
        self.text_renderer = Some((mesh, material));
    }

    pub fn draw(&mut self, global_renderer: &mut GlobalRenderer) {
        let (mesh, material) = self.sprites_renderer.as_mut().unwrap();
        global_renderer.draw_instanced_with_buffer(
            mesh,
            &mut material.borrow_mut(),
            &mut self.sprites_instance_data,
            BufferResizeMode::Discard
        );

        let (mesh, material) = self.text_renderer.as_mut().unwrap();

        global_renderer.set_push_constant(&material.borrow().texture_idx);
        global_renderer.draw_instanced_with_buffer(
            mesh,
            &mut material.borrow_mut(),
            &mut self.text_instance_data,
            BufferResizeMode::Discard
        );
    }

    pub fn add_inline_sprite(&mut self, sprite: &mut dyn UiElement) {
        sprite.draw(self);
    }

    pub fn add_inline_text(&mut self, text: &str, font: &FontInfo, position: Vec2, color: Color3b, shadow: bool) {
        Text::gen_mesh(
            &mut self.text_instance_data,
            text,
            font,
            position,
            shadow,
            color
        );
    }

    pub fn add_sprite(&mut self, data: SpritesVertices) { self.sprites_instance_data.push(data) }
    pub fn add_text(&mut self, data: TextVertices) { self.text_instance_data.push(data) }
}
