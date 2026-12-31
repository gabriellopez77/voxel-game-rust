use std::{
    path::PathBuf,
    collections::HashMap,
    rc::Rc,
    str::FromStr,
    f32,
};

use image::DynamicImage;

use crate::{
    math::Vec3, render::{
        GlobalRenderer, Texture,
    }, resources::{FontInfo, ModelsManager}, ui::ButtonsStyles,
};


pub struct ResourcesManager {
    pub shader_path: String,
    pub textures_path: String,
    pub models_path: String,

    pub world_texture: Texture,
    pub ui_sprites_texture: Texture,
    pub ui_fonts_texture: Texture,
    pub sky_bodies_texture: Texture,
    pub game_title_texture: Texture,

    fonts: HashMap<&'static str, Rc<FontInfo>>,
    pub models_manager: ModelsManager,

    pub ui_buttons_styles: ButtonsStyles,
}

impl ResourcesManager {
    pub fn new() -> Self {
        let project_path: &'static str = env!("CARGO_MANIFEST_DIR");

        Self {
            shader_path: format!(r"{project_path}\assets\shaders"),
            textures_path: format!(r"{project_path}\assets\textures"),
            models_path: format!(r"{project_path}\assets\models"),

            world_texture: Texture::new(),
            ui_sprites_texture: Texture::new(),
            ui_fonts_texture: Texture::new(),
            sky_bodies_texture: Texture::new(),
            game_title_texture: Texture::new(),

            fonts: HashMap::new(),
            models_manager: ModelsManager::new(),

            ui_buttons_styles: ButtonsStyles::new(),
        }
    }

    pub fn start(&mut self, global_renderer: &mut GlobalRenderer) {
        // read atlas and textures
        let mut images = Vec::<PathBuf>::new();


        let _ = Self::get_files_in_directory(&mut images, &format!("{}/blocks", self.textures_path), "png");
        let _ = Self::get_files_in_directory(&mut images, &format!("{}/items", self.textures_path), "png");
        self.world_texture = Texture::from_atlas(global_renderer, &images, 256, 256);

        images.clear();
        let _ = Self::get_files_in_directory(&mut images, &format!("{}/ui", self.textures_path), "png");
        let _ = Self::get_files_in_directory(&mut images, &format!("{}/ui/buttons", self.textures_path), "png");
        self.ui_sprites_texture = Texture::from_atlas(global_renderer, &images, 256, 256);

        images.clear();
        let _ = Self::get_files_in_directory(&mut images, &format!("{}/fonts", self.textures_path), "png");
        self.ui_fonts_texture = Texture::from_atlas(global_renderer, &images, 256, 256);

        self.game_title_texture = Texture::from_file(global_renderer, &format!("{}/game_title.png", self.textures_path));

        let misc_images = [
            PathBuf::from_str(&format!(r"{}\misc\moon.png", self.textures_path)).unwrap(),
            PathBuf::from_str(&format!(r"{}\misc\sun.png", self.textures_path)).unwrap(),
        ];

        self.sky_bodies_texture = Texture::from_atlas(global_renderer, &misc_images, 96, 96);

        // load fonts
        {
            let path = format!("{}/fonts/default_font.json", self.textures_path);
            self.fonts.insert("default", Rc::new(FontInfo::create_from_file(&path, "default_font", &self.ui_fonts_texture)));
        }

        self.models_manager.read_models(&self.models_path, &self.world_texture);
        self.ui_buttons_styles.load_styles(&format!("{}/ui/buttons/buttons.json", self.textures_path), &self.ui_sprites_texture);
    }

    pub fn cleanup(&mut self) {
        self.world_texture.destroy();
        self.ui_sprites_texture.destroy();
        self.ui_fonts_texture.destroy();
        self.sky_bodies_texture.destroy();
    }

    pub fn get_font(&self, name: &str) -> Rc<FontInfo> {
        if let Some(font) = self.fonts.get(name) {
            return font.clone();
        }

        panic!("invalid font: {}", name);
    }

    pub fn read_texture(&self, relative_path: &str) -> DynamicImage {
        image::open(format!(r"{}\{relative_path}", self.textures_path)).expect("Failed to load texture")
    }

    pub fn get_files_in_directory(buffer: &mut Vec<PathBuf>, path: &str, extension: &str) -> Result<(), std::io::Error> {
        let dir = match std::fs::read_dir(path) {
            Ok(d) => d,
            Err(err) => return Err(err),
        };

        for file in dir {
            let file_path = file.unwrap().path();

            if let Some(file_extension) = file_path.extension() && file_extension == extension {
                buffer.push(file_path);
            }
        }

        return Ok(());
    }

    pub fn gen_sphere(stacks: f32, slices: f32) -> (Vec<Vec3>, Vec<u32>) {
        let mut vertices: Vec<Vec3> = Vec::with_capacity(((stacks + 1.0) * (slices + 1.0)) as usize);
        let mut indices: Vec<u32> = Vec::with_capacity((stacks * slices * 6.0) as usize);

        for i in 0..=stacks as i32 {
            let theta = i as f32 / stacks * f32::consts::PI;
            let sin_theta = theta.sin();
            let cos_theta = theta.cos();

            for j in 0..=slices as i32 {
                let phi = j as f32 / slices * 2.0 * f32::consts::PI;
                let sin_phi = phi.sin();
                let cos_phi = phi.cos();

                vertices.push(Vec3 {
                    x: sin_theta * cos_phi,
                    y: cos_theta,
                    z: sin_theta * sin_phi
                });
            }
        }

        for i in 0..stacks as u32 {
            for j in 0.. slices as u32 {
                let first = i * (slices as u32 + 1) + j;
                let second = first + slices as u32 + 1;

                indices.push(first);
                indices.push(second);
                indices.push(first + 1);

                indices.push(second);
                indices.push(second + 1);
                indices.push(first + 1);
            }
        }

        return (vertices, indices);
    }

    pub fn gen_indices(vertices_len: usize, vec: &mut Vec<u32>) {
        let indices_count = vertices_len / 4;
        let required_capacity = indices_count * 6;

        if vec.capacity() < required_capacity {
            vec.reserve(required_capacity);
        }

        let mut current_index = 0;

        for _ in 0..indices_count {
            vec.push(current_index + 0);
            vec.push(current_index + 1);
            vec.push(current_index + 3);

            vec.push(current_index + 1);
            vec.push(current_index + 2);
            vec.push(current_index + 3);

            current_index += 4;
        }
    }
}
