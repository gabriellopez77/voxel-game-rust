use crate::{math::{Vec2, Vec4}, render::Texture};


#[derive(Clone, Copy)]
pub struct TexCoords {
    pub minx: f32,
    pub miny: f32,
    pub maxx: f32,
    pub maxy: f32,

    is_normalized: bool,

    texture_idx: u32,
    texture_size: Vec2,
}

impl TexCoords {
    pub const DEFAULT: Self = Self {
        minx: 0.0,
        miny: 0.0,
        maxx: 1.0,
        maxy: 1.0,
        is_normalized: true,
        texture_idx: 0,
        texture_size: Vec2::new(2.0, 2.0)
    };

    pub fn from_texture(texture: &Texture, is_normalized: bool, minx: f32, miny: f32, maxx: f32, maxy: f32) -> Self {
        Self {
            minx,
            miny,
            maxx,
            maxy,

            is_normalized,

            texture_idx: texture.get_idx(),
            texture_size: texture.get_size()
        }
    }

    pub fn new_default_idx(texture: &Texture) -> Self {
        let mut coords = Self::DEFAULT;

        coords.texture_idx = texture.get_idx();

        return coords;
    }

    pub fn get_texture_size(&self) -> Vec2 { self.texture_size }
    pub fn get_idx(&self) -> u32 { self.texture_idx }

    pub fn to_uv(&self) -> Vec4 {
        let coords = Vec4::new(self.minx, self.miny, self.maxx, self.maxy);

        if self.is_normalized {
            return coords;
        }

        let tex_size = self.texture_size;
        return coords / Vec4::new(tex_size.x, tex_size.y, tex_size.x, tex_size.y);
    }

    pub fn normalized(&self) -> Self {
        if self.is_normalized {
            return self.clone();
        }

        return TexCoords {
            minx: self.minx / self.texture_size.x,
            miny: self.miny / self.texture_size.y,
            maxx: self.maxx / self.texture_size.x,
            maxy: self.maxy / self.texture_size.y,

            is_normalized: true,

            texture_idx: self.texture_idx,

            texture_size: self.texture_size
        };
    }

    pub fn denormalized(&self) -> Self {
        if !self.is_normalized {
            return self.clone();
        }

        return TexCoords {
            minx: self.minx * self.texture_size.x,
            miny: self.miny * self.texture_size.y,
            maxx: self.maxx * self.texture_size.x,
            maxy: self.maxy * self.texture_size.y,

            is_normalized: false,

            texture_idx: self.texture_idx,

            texture_size: self.texture_size
        };
    }

    pub fn get_sub_coords(&self, mut x: f32, mut y: f32, mut width: f32, mut height: f32) -> Self {
        if self.is_normalized {
            x = x / self.texture_size.x;
            y = y / self.texture_size.y;
            width = width / self.texture_size.x;
            height = height / self.texture_size.y;
        }

        let mut sub_coords = self.clone();

        sub_coords.minx = self.minx + x;
        sub_coords.miny = self.miny + y;
        sub_coords.maxx = self.minx + x + width;
        sub_coords.maxy = self.miny + y + height;

        return sub_coords;
    }

    pub fn get_size(&self) -> Vec2 {
        let size = Vec2::new(self.maxx - self.minx, self.maxy - self.miny);

        if self.is_normalized {
            return size * self.texture_size;
        }

        return size;
    }
}
