use serde::Deserialize;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

use crate::{
    math::{self, Transform, Vec2, Vec3},
    render::{
        Mesh,
        Texture,
        core::gpu_buffer::BufferFlags,
        vertices_data::BlockItemVertices
    },
    resources::{
        ItemBlockModel,
        ResourcesManager,
        TexCoords,
        item_block_model::ItemDisplayInfo
    },
};

#[derive(Deserialize)]
struct TransformDisplayInfo {
    position: [f32; 3],
    rotation: [f32; 3],
    scale: [f32; 3],
}

#[derive(Deserialize)]
struct PresetProfileInfo {
    name: String,

    firstperson: Option<TransformDisplayInfo>,
    ground: Option<TransformDisplayInfo>,
}

#[derive(Deserialize)]
struct PresetInfo {
    #[serde(rename = "playerHand")]
    player_hand: HashMap<String, TransformDisplayInfo>,

    sets: Vec<PresetProfileInfo>,
}

pub struct ModelsManager {
    error_model: Option<Arc<ItemBlockModel>>,
    hand_model: Option<Arc<ItemBlockModel>>,

    right_hand_transform: Transform,
    left_hand_transform: Transform,

    models: HashMap<String, Arc<ItemBlockModel>>,

    display_presets: HashMap<String, ItemDisplayInfo>,
}

impl ModelsManager {
    pub fn new() -> Self {
        Self {
            error_model: None,
            hand_model: None,

            right_hand_transform: Transform::new(),
            left_hand_transform: Transform::new(),

            models: HashMap::new(),

            display_presets: HashMap::new(),
        }
    }

    pub fn get_model(&self, name: &str) -> Arc<ItemBlockModel> {
        if let Some(model) = self.models.get(name) {
            return model.clone();
        }

        return self.error_model.as_ref().unwrap().clone();
    }

    pub fn get_right_hand_transform(&self) -> &Transform { &self.right_hand_transform }
    pub fn get_left_hand_transform(&self) -> &Transform { &self.right_hand_transform }

    pub fn get_hand_model(&self) -> Arc<ItemBlockModel> { self.hand_model.as_ref().unwrap().clone() }

    pub fn get_error_model(&self) -> Arc<ItemBlockModel> { self.error_model.as_ref().unwrap().clone() }

    pub fn read_models(&mut self, models_dir: &str, world_texture: &Texture) {
        let mut blocks_path = Vec::<PathBuf>::new();
        let _ = ResourcesManager::get_files_in_directory(&mut blocks_path, &format!(r"{}\blocks", models_dir), "json");

        let hand_path = format!(r"{}\misc\hand.json", models_dir);

        self.read_presets(models_dir);

        // load error model
        self.error_model = Some(Arc::new(ItemBlockModel::new_error_model(world_texture, &self.display_presets)));

        self.hand_model = match ItemBlockModel::new_model(&models_dir, &hand_path, world_texture, &self.display_presets) {
            Ok(model) => Some(Arc::new(model)),
            Err(err) => {
                println!("{err}");
                Some(self.error_model.as_ref().unwrap().clone())
            }
        };

        for path in &blocks_path {
            if let Some(path_utf8) = path.to_str() && let Some(block_name) = path.file_stem().unwrap().to_str() {
                let model = match ItemBlockModel::new_block_model(&models_dir, &path_utf8, block_name, world_texture, &self.display_presets) {
                    Ok(model) => Arc::new(model),
                    Err(err) => {
                        println!("{err}");
                        self.error_model.as_ref().unwrap().clone()
                    }
                };

                let name = path.file_stem().unwrap().to_str().unwrap().to_string();
                self.models.insert(name, model);
            }
        }

        //for path in &items_paths {
        //    if let Some(path_utf8) = path.to_str() {
        //        let model = ItemBlockModel::new_model(&models_dir, &path_utf8, world_texture, &self.display_presets);

        //        load(path, model);
        //    }
        //}

        self.models.insert("playerHand".to_string(), self.hand_model.as_ref().unwrap().clone());
        self.models.insert("error_404".to_string(), self.error_model.as_ref().unwrap().clone());

    }

    pub fn read_presets(&mut self, models_dir: &str) {
        let file_content = std::fs::read_to_string(&format!("{}/display_presets.json", models_dir));

        if let Ok(content) = file_content {
            match serde_json::from_str::<PresetInfo>(&content) {
                Ok(info) => {
                    if let Some(hand_display) = info.player_hand.get("right") {
                        self.right_hand_transform = Transform {
                            position: Vec3::from_arr(hand_display.position),
                            rotation: Vec3::from_arr(hand_display.rotation),
                            scale: Vec3::from_arr(hand_display.scale),
                        };
                    }

                    if let Some(hand_display) = info.player_hand.get("left") {
                        self.left_hand_transform = Transform {
                            position: Vec3::from_arr(hand_display.position),
                            rotation: Vec3::from_arr(hand_display.rotation),
                            scale: Vec3::from_arr(hand_display.scale),
                        };
                    }

                    for set in info.sets {
                        let firstperson_display = if let Some(preset_info) = set.firstperson {
                            Transform::from(
                                Vec3::from_arr(preset_info.position),
                                Vec3::from_arr(preset_info.rotation),
                                Vec3::from_arr(preset_info.scale),
                            )
                        } else { ItemDisplayInfo::DEFAULT.firstperson };

                        let ground_display = if let Some(preset_info) = set.ground {
                            Transform::from(
                                Vec3::from_arr(preset_info.position),
                                Vec3::from_arr(preset_info.rotation),
                                Vec3::from_arr(preset_info.scale),
                            )
                        } else { ItemDisplayInfo::DEFAULT.ground };

                        self.display_presets.insert(set.name, ItemDisplayInfo {
                            firstperson: firstperson_display,
                            ground: ground_display
                        });
                    }
                },
                Err(err) => println!("{}", err),
            }
        }
    }

    pub fn create_mesh_from_item_block_model(model: &ItemBlockModel) -> Mesh {
        let mut unified_vertices = Vec::<BlockItemVertices>::with_capacity(
            model.nothing_vertices.len() + model.up_vertices.len() +
            model.down_vertices.len() + model.south_vertices.len() +
            model.north_vertices.len() + model.west_vertices.len() +
            model.east_vertices.len()
        );

        unified_vertices.extend_from_slice(&model.nothing_vertices);
        unified_vertices.extend_from_slice(&model.up_vertices);
        unified_vertices.extend_from_slice(&model.down_vertices);
        unified_vertices.extend_from_slice(&model.south_vertices);
        unified_vertices.extend_from_slice(&model.north_vertices);
        unified_vertices.extend_from_slice(&model.west_vertices);
        unified_vertices.extend_from_slice(&model.east_vertices);

        // model is empty
        if unified_vertices.is_empty() {
            return Mesh::new()
        }

        let mut indices = Vec::new();
        ResourcesManager::gen_indices(unified_vertices.len(), &mut indices);

        let mut mesh = Mesh::new();
        mesh.set(&unified_vertices, &indices, BufferFlags::VRAM | BufferFlags::ONCE);

        return mesh;
    }

    pub fn create_shape_from_texture(texture: &Texture, minx: u32, miny: u32, width: u32, height: u32) -> Mesh {
        let pixels = texture.get_data_as_color4();
        let tex_size = texture.get_size();
        let tex_sizei = tex_size.x as u32;

        let mut mesh = Mesh::new();
        let mut vertices: Vec<BlockItemVertices> = Vec::new();

        // br: todo o modelo tem que caber em um cubo de 1x1x1
        let scale = 1.0 / Vec3::new(width as f32, height as f32, 16.0);
        let tex_coords = TexCoords::from_texture(&texture, false, minx as f32, miny as f32, (minx + width) as f32, (miny + height) as f32).normalized();
        let mut offset = Vec3::new(0.0, 0.0, 7.5);

        // create only 1 quad for front and back face

        // north
        vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 1.0, 0.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, -1.0), uv: Vec2::new(tex_coords.maxx, tex_coords.miny), shade: true });
        vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 0.0, 0.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, -1.0), uv: Vec2::new(tex_coords.maxx, tex_coords.maxy), shade: true });
        vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 0.0, 0.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, -1.0), uv: Vec2::new(tex_coords.minx, tex_coords.maxy), shade: true });
        vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 1.0, 0.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, -1.0), uv: Vec2::new(tex_coords.minx, tex_coords.miny), shade: true });

        // south
        vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 1.0, 1.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, 1.0), uv: Vec2::new(tex_coords.minx, tex_coords.miny), shade: true });
        vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 0.0, 1.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, 1.0), uv: Vec2::new(tex_coords.minx, tex_coords.maxy), shade: true });
        vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 0.0, 1.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, 1.0), uv: Vec2::new(tex_coords.maxx, tex_coords.maxy), shade: true });
        vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 1.0, 1.0) + offset) * Vec3::new(width as f32, height as f32, 1.0) * scale, normal: Vec3::new(0.0, 0.0, 1.0), uv: Vec2::new(tex_coords.maxx, tex_coords.miny), shade: true });

        for x in 0..width {
            for y in 0..height {
                // invert (0 - height) to (height - 0), because the image data is inverted in Y axis
                let yy = (height -1) - y;

                let currentx = minx + x;
                let currenty = miny + yy;

                let pixel = pixels[math::get_pixel_index(tex_size.x as u32, currentx, currenty)];

                if pixel.a == 0 { continue }


                let tex1 = Vec2::new(currentx as f32, currenty as f32) / tex_size;
                let tex2 = Vec2::new(currentx as f32, currenty as f32) / tex_size;
                let tex3 = Vec2::new(currentx as f32, currenty as f32) / tex_size;
                let tex4 = Vec2::new(currentx as f32, currenty as f32) / tex_size;

                offset = Vec3::new(x as f32, y as f32, 7.5);


                // up and down cullface logic need be inverted *why??*

                // up
                if yy == 0 || (yy > 0 && pixels[math::get_pixel_index(tex_sizei, currentx, currenty - 1)].a == 0) {
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 1.0, 1.0) + offset) * scale, normal: Vec3::new(0.0, 1.0, 0.0), uv: tex1, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 1.0, 1.0) + offset) * scale, normal: Vec3::new(0.0, 1.0, 0.0), uv: tex2, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 1.0, 0.0) + offset) * scale, normal: Vec3::new(0.0, 1.0, 0.0), uv: tex3, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 1.0, 0.0) + offset) * scale, normal: Vec3::new(0.0, 1.0, 0.0), uv: tex4, shade: true });
                }

                // down
                if yy == height -1 || (yy < height - 1 && pixels[math::get_pixel_index(tex_sizei, currentx, currenty + 1)].a == 0) {
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 0.0, 1.0) + offset) * scale, normal: Vec3::new(0.0, -1.0, 0.0), uv: tex1, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 0.0, 1.0) + offset) * scale, normal: Vec3::new(0.0, -1.0, 0.0), uv: tex2, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 0.0, 0.0) + offset) * scale, normal: Vec3::new(0.0, -1.0, 0.0), uv: tex3, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 0.0, 0.0) + offset) * scale, normal: Vec3::new(0.0, -1.0, 0.0), uv: tex4, shade: true });
                }

                // west
                if x == 0 || (x > 0 && pixels[math::get_pixel_index(tex_sizei, currentx - 1, currenty)].a == 0) {
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 1.0, 0.0) + offset) * scale, normal: Vec3::new(-1.0, 0.0, 0.0), uv: tex1, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 0.0, 0.0) + offset) * scale, normal: Vec3::new(-1.0, 0.0, 0.0), uv: tex2, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 0.0, 1.0) + offset) * scale, normal: Vec3::new(-1.0, 0.0, 0.0), uv: tex3, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(0.0, 1.0, 1.0) + offset) * scale, normal: Vec3::new(-1.0, 0.0, 0.0), uv: tex4, shade: true });
                }

                // east
                if x == width - 1 || (x < width - 1 && pixels[math::get_pixel_index(tex_sizei, currentx + 1, currenty)].a == 0) {
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 1.0, 1.0) + offset) * scale, normal: Vec3::new(1.0, 0.0, 0.0), uv: tex1, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 0.0, 1.0) + offset) * scale, normal: Vec3::new(1.0, 0.0, 0.0), uv: tex2, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 0.0, 0.0) + offset) * scale, normal: Vec3::new(1.0, 0.0, 0.0), uv: tex3, shade: true });
                    vertices.push(BlockItemVertices { vertices: (Vec3::new(1.0, 1.0, 0.0) + offset) * scale, normal: Vec3::new(1.0, 0.0, 0.0), uv: tex4, shade: true });
                }
            }
        }

        let mut indices = Vec::new();
        ResourcesManager::gen_indices(vertices.len(), &mut indices);

        mesh.set(&vertices, &indices, BufferFlags::VRAM | BufferFlags::ONCE);
        return mesh;
    }
}
