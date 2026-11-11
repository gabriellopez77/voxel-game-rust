use std::{collections::HashMap, path::PathBuf};
use ash::vk;

use crate::math::{Color4b, Vec2};
use super::core::{RawTexture, vulkan_app};
use crate::resources::{TexCoords, texture_atlas};

pub struct Texture {
    pub raw_texture: RawTexture,

    size: Vec2,
    data: Vec<u8>,

    error_coords: (Vec2, TexCoords),
    textures_coords: HashMap<String, (Vec2, TexCoords)>,
}

impl Texture {
    pub fn new() -> Self {
        Self {
            raw_texture: RawTexture::new(),

            size: Vec2::ZERO,
            data: Vec::new(),

            error_coords: (Vec2::ZERO, TexCoords::default()),
            textures_coords: HashMap::new(),
        }
    }

    pub fn from_file(path: &str) -> Self {
        let img = image::open(path).expect(&format!("Failed to open: {path}"));
        let pixels = img.as_rgba8().unwrap().as_raw();

        return Self::from_pixels(pixels, img.width() as i32, img.height() as i32);
    }

    pub fn from_pixels(pixels: &[u8], width: i32, height: i32) -> Self {
        let mut raw_texture = RawTexture::new();
        raw_texture.create(
            &mut vulkan_app::get_mut(),
            width as u32,
            height as u32,
            pixels,
            vk::Filter::NEAREST,
            vk::SamplerAddressMode::REPEAT
        );

        return Self {
            raw_texture,

            size: Vec2::new(width as f32, height as f32),
            data: pixels.to_vec(),

            error_coords: (Vec2::ZERO, TexCoords::default()),
            textures_coords: HashMap::new(),
        }
    }

    pub fn from_atlas(images: &[PathBuf], width: i32, height: i32) -> Self {
        let (pixels, coords) = texture_atlas::create(images, width, height);

        let mut tex = Self::from_pixels(&pixels, width, height);

        tex.textures_coords.reserve(coords.len());

        // insert texCoords
        for (name, coords) in coords {
            tex.textures_coords.insert(name, coords);
        }

        // validate atlas
        tex.error_coords = *tex.textures_coords.get("error_404").expect("atlas does not have error texture!");

        return tex;
    }

    pub fn destroy(&mut self) {
        self.raw_texture.destroy(&mut vulkan_app::get_mut());
    }

    pub fn get_size(&self) -> Vec2 { self.size }

    pub fn get_data(&self) -> &[u8] { &self.data }

    pub fn get_data_as_color4(&self) -> &[Color4b] {
        let (_, middle, _) = unsafe { self.data.align_to::<Color4b>() };

        return middle;
    }

    /// normalized coords
    pub fn get_coords(&self, name: &str) -> TexCoords {
        if let Some(tex) = self.textures_coords.get(name) { return tex.1; }

        return self.get_error_coords();
    }

    pub fn get_atlas_tex_size(&self, name: &str) -> Vec2 {
        if let Some(tex) = self.textures_coords.get(name) { return tex.0; }

        return self.get_error_atlas_tex_size();
    }

    /// normalized coords
    pub fn get_error_coords(&self) -> TexCoords { self.error_coords.1 }
    pub fn get_error_atlas_tex_size(&self) -> Vec2 { self.error_coords.0 }
}
