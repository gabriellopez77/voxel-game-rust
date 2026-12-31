use crate::{
    math::{Color4b, Vec2, Vec4}, render::{
        Texture, UiRenderer, vertices_data::SpritesVertices,
    }, resources::TexCoords, ui::tools::UiElement,
};


pub struct Sprite {
    position: Vec2,
    size: Vec2,
    uv: Vec4,
    texture_idx: u32,

    pub color: Color4b,
}

impl UiElement for Sprite {
    fn get_pos(&self) -> Vec2 { self.position }
    fn set_pos(&mut self, x: f32, y: f32) { self.position = Vec2::new(x, y) }

    fn get_size(&self) -> Vec2 { self.size }
    fn set_size(&mut self, x: f32, y: f32) { self.size = Vec2::new(x, y) }

    fn draw(&mut self, renderer: &mut UiRenderer) {
        let pos = self.get_pos();
        let size = self.get_size();

        renderer.add_sprite(SpritesVertices{
            position: [pos.x as i16, pos.y as i16],
            size: [size.x as i16, size.y as i16],
            uv: self.uv,
            color: self.color,
            texture_idx: self.texture_idx,
        })
    }
}

impl Sprite {
    pub const fn new() -> Self {
        Self {
            position: Vec2::ZERO,
            size: Vec2::ZERO,
            uv: Vec4::ZERO,
            texture_idx: u32::MAX,

            color: Color4b::WHITE,
        }
    }

    pub fn from(position: Vec2, size: Vec2, tex_coords: &TexCoords, color: Option<Color4b>) -> Self {
         Self {
             position,
             size,
             uv: tex_coords.to_uv(),
             texture_idx: tex_coords.get_idx(),

             color: color.unwrap_or(Color4b::WHITE),
         }
    }

    pub fn set_texture_from_coords(&mut self, coords: &TexCoords) {
        self.texture_idx = coords.get_idx();
        self.uv = coords.to_uv();
    }

    pub fn set_texture_from_atlas(&mut self, texture: &Texture, name: &str) {
        self.texture_idx = texture.get_idx();
        self.uv = texture.get_coords(name).to_uv();
    }

    pub fn set_texture(&mut self, texture: &Texture) {
        self.texture_idx = texture.get_idx();
        self.uv = TexCoords::DEFAULT.to_uv()
    }
}
