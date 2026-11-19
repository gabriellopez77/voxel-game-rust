use std::{collections::HashMap, path::PathBuf};
use ash::vk;

use crate::{math::{Color4b, Vec2}, render::GlobalRenderer};
use super::core::{RawTexture, vulkan_app};
use crate::resources::{TexCoords, texture_atlas};

pub struct Texture {
    raw_texture: RawTexture,

    size: Vec2,
    data: Vec<u8>,

    textures_coords: HashMap<String, TexCoords>,
}

impl Texture {
    pub fn new() -> Self {
        Self {
            raw_texture: RawTexture::new(),

            size: Vec2::ZERO,
            data: Vec::new(),

            textures_coords: HashMap::new(),
        }
    }

    pub fn from_file(global_renderer: &mut GlobalRenderer, path: &str) -> Self {
        let img = image::open(path).expect(&format!("Failed to open: {path}"));
        let pixels = img.as_rgba8().unwrap().as_raw();

        return Self::from_pixels(global_renderer, pixels, img.width() as i32, img.height() as i32);
    }

    pub fn from_pixels(global_renderer: &mut GlobalRenderer, pixels: &[u8], width: i32, height: i32) -> Self {
        let mut raw_texture = RawTexture::new();
        raw_texture.create(
            &mut vulkan_app::get_mut(),
            width as u32,
            height as u32,
            pixels,
            vk::Filter::NEAREST,
            vk::SamplerAddressMode::REPEAT
        );

        global_renderer.register_texture(&mut raw_texture);

        return Self {
            raw_texture,

            size: Vec2::new(width as f32, height as f32),
            data: pixels.to_vec(),

            textures_coords: HashMap::new(),
        }
    }

    pub fn from_atlas(global_renderer: &mut GlobalRenderer, images: &[PathBuf], width: i32, height: i32) -> Self {
        let (pixels, coords) = texture_atlas::create(images, width, height);

        let mut instance = Self::from_pixels(global_renderer, &pixels, width, height);

        instance.textures_coords.reserve(coords.len());

        // insert texCoords
        for (name, coords) in coords {
            instance.textures_coords.insert(name,
                TexCoords::from_texture(
                    &instance,
                    false,
                    coords.x,
                    coords.y,
                    coords.z,
                    coords.w
                ).normalized()
            );
        }

        return instance;
    }

    pub fn destroy(&mut self) {
        self.raw_texture.destroy(&mut vulkan_app::get_mut());
    }

    pub fn get_idx(&self) -> u32 { self.raw_texture.indexing_idx }

    pub fn get_size(&self) -> Vec2 { self.size }

    pub fn get_data_as_color4(&self) -> &[Color4b] {
        let (_, middle, _) = unsafe { self.data.align_to::<Color4b>() };

        return middle;
    }

    pub fn get_coords(&self, name: &str) -> TexCoords {
        if let Some(coords) = self.textures_coords.get(name) { return *coords; }

        return TexCoords::DEFAULT;
    }
}
