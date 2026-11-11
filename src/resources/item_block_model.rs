use std::{cell::RefCell, collections::HashMap, rc::Rc};
use serde::Deserialize;

use crate::{
    math::{Matrix4, Transform, Vec2, Vec3, Vec4}, render::{
        Mesh, Texture, vertices_data::BlockItemVertices
    }, resources::{ModelsManager, TexCoords},
};


const SCALE: f32 = 1.0 / 16.0;
const TEXTURE_NORMALIZE_FACTOR: f32 = 16.0;

const ERROR_MODEL: &'static str =
"{
    \"textures\": {
    \"0\": \"blocks/error_404\"
    },
	\"elements\": [
		{
			\"from\": [0, 0, 0],
            \"to\": [16, 16, 16],
			\"faces\": {
				\"north\": {\"uv\": [0, 0, 16, 16], \"texture\": \"#0\", \"cullface\": \"north\"},
                \"east\":  {\"uv\": [0, 0, 16, 16], \"texture\": \"#0\", \"cullface\": \"east\"},
                \"south\": {\"uv\": [0, 0, 16, 16], \"texture\": \"#0\", \"cullface\": \"south\"},
                \"west\":  {\"uv\": [0, 0, 16, 16], \"texture\": \"#0\", \"cullface\": \"west\"},
                \"up\":    {\"uv\": [0, 0, 16, 16], \"texture\": \"#0\", \"cullface\": \"up\"},
                \"down\":  {\"uv\": [0, 0, 16, 16], \"texture\": \"#0\", \"cullface\": \"down\"}
			}
		}
	]
}";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotateAxis { X, Y, Z }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotateDegrees { Neg270, Neg180, Neg90, Zero, Pos60, Pos90, Pos180, Pos270 }

impl RotateDegrees {
    pub fn to_degrees(self) -> f32 {
        return match self {
            RotateDegrees::Neg270 => -2700.0,
            RotateDegrees::Neg180 => -180.0,
            RotateDegrees::Neg90 => -90.0,
            RotateDegrees::Zero => 0.0,
            RotateDegrees::Pos60 => 60.0,
            RotateDegrees::Pos90 => 90.0,
            RotateDegrees::Pos180 => 180.0,
            RotateDegrees::Pos270 => 270.0,
        }
    }
}

#[derive(Clone, Default)]
pub struct ItemDisplayInfo {
    pub firstperson: Transform,
    pub ground: Transform,
}

impl ItemDisplayInfo {
    pub const DEFAULT: Self = Self {
        firstperson: Transform::from(Vec3::ZERO, Vec3::ZERO, Vec3::from1(0.75)),
        ground: Transform::from(Vec3::ZERO, Vec3::ZERO, Vec3::from1(0.75)),
    };
}

#[derive(Clone)]
pub struct ItemBlockModel {
    pub nothing_vertices: Vec<BlockItemVertices>,
    pub up_vertices: Vec<BlockItemVertices>,
    pub down_vertices: Vec<BlockItemVertices>,
    pub south_vertices: Vec<BlockItemVertices>,
    pub north_vertices: Vec<BlockItemVertices>,
    pub west_vertices: Vec<BlockItemVertices>,
    pub east_vertices: Vec<BlockItemVertices>,

    pub particle_coords: TexCoords,
    pub ambient_occlusion: bool,

    pub icon_coords: TexCoords,

    pub display_info: ItemDisplayInfo,

    pub mesh: (Vec3, Rc<RefCell<Mesh>>),
}

impl Default for ItemBlockModel {
    fn default() -> Self {
        Self {
            nothing_vertices: Vec::default(),
            up_vertices: Vec::default(),
            down_vertices: Vec::default(),
            south_vertices: Vec::default(),
            north_vertices: Vec::default(),
            west_vertices: Vec::default(),
            east_vertices: Vec::default(),

            particle_coords: TexCoords::default(),
            ambient_occlusion: false,

            icon_coords: TexCoords::default(),

            display_info: ItemDisplayInfo::default(),

            mesh: (Vec3::from1(16.0) * SCALE, Rc::new(RefCell::new(Mesh::new()))),
        }
    }
}

impl ItemBlockModel {
    pub fn new_model(
        models_path: &str,
        path: &str,
        texture: &Texture,
        display_presets: &HashMap<String, ItemDisplayInfo>
    ) -> Result<Self, String> {
        let file_content = match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(err) => return Err(err.to_string())
        };

        let mut instance = Self::default();

        return match instance.read(models_path, &file_content, texture, display_presets) {
            Ok(()) => {
                // if mesh is not set, then that model does not have a 3d shape, then create a mesh from the model
                if instance.mesh.1.borrow().get_index_count() == 0 {
                    *instance.mesh.1.borrow_mut() = ModelsManager::create_mesh_from_item_block_model(&instance);
                }

                Ok(instance)
            },
            Err(err) => Err(err)
        }
    }

    pub fn new_block_model(
        models_path: &str,
        path: &str,
        block_name: &str,
        texture: &Texture,
        display_presets: &HashMap<String, ItemDisplayInfo>
    ) -> Result<Self, String> {
        let file_content = match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(err) => return Err(err.to_string())
        };

        let mut instance = Self::default();

        return match instance.read(models_path, &file_content, texture, display_presets) {
            Ok(()) => {
                let item_path = format!("{}/items/{}.json", models_path, block_name);
                let item_model = Self::new_model(models_path, &item_path, texture, display_presets);

                if let Ok(item_model) = item_model {
                    // if mesh is not set, then that model does not have a 3d shape, then create a mesh from the model
                    if item_model.mesh.1.borrow().get_index_count() == 0 {
                        *instance.mesh.1.borrow_mut() = ModelsManager::create_mesh_from_item_block_model(&item_model);
                    }
                    else {
                        instance.mesh = item_model.mesh.clone();
                    }

                    instance.display_info = item_model.display_info;
                }
                else {
                    *instance.mesh.1.borrow_mut() = ModelsManager::create_mesh_from_item_block_model(&instance);
                }

                Ok(instance)
            }
            Err(err) => Err(err)
        }
    }

    pub fn new_error_model(texture: &Texture, display_presets: &HashMap<String, ItemDisplayInfo>) -> Self {
        let mut instance = Self::default();

        return match instance.read("", &ERROR_MODEL, texture, display_presets) {
            Ok(()) => {
                *instance.mesh.1.borrow_mut() = ModelsManager::create_mesh_from_item_block_model(&instance);

                instance
            },
            Err(err) => panic!("error to load error model: {}", err.to_string())
        }
    }

    pub fn get_mesh(&self) -> (Vec3, Rc<RefCell<Mesh>>) {
        self.mesh.clone()
    }

    pub fn rotate_clone(&self, origin: Vec3, axis: RotateAxis, angle: RotateDegrees) -> Self {
        let origin = origin * SCALE;

        let mut clone = self.clone();

        let mut rotate_matrix = Matrix4::IDENTITY;
        match axis {
            RotateAxis::X => rotate_matrix.rotate_x(angle.to_degrees()),
            RotateAxis::Y => rotate_matrix.rotate_y(angle.to_degrees()),
            RotateAxis::Z => rotate_matrix.rotate_z(angle.to_degrees()),
        }

        let rotate_func = |vertices: &mut Vec<BlockItemVertices>| {
            for i in (0..vertices.len()).step_by(4) {
                let mut vert1 = vertices[i + 0].vertices;
                let mut vert2 = vertices[i + 1].vertices;
                let mut vert3 = vertices[i + 2].vertices;
                let mut vert4 = vertices[i + 3].vertices;

                let mut normal = vertices[i + 0].normal;

                Self::rotate_face(
                    &mut vert1, &mut vert2, &mut vert3, &mut vert4,
                    &mut normal, origin, &rotate_matrix
                );

                vertices[i + 0].vertices = vert1;
                vertices[i + 1].vertices = vert2;
                vertices[i + 2].vertices = vert3;
                vertices[i + 3].vertices = vert4;

                vertices[i + 0].normal = normal;
                vertices[i + 1].normal = normal;
                vertices[i + 2].normal = normal;
                vertices[i + 3].normal = normal;
            }
        };

        rotate_func(&mut clone.nothing_vertices);
        rotate_func(&mut clone.up_vertices);
        rotate_func(&mut clone.down_vertices);
        rotate_func(&mut clone.south_vertices);
        rotate_func(&mut clone.north_vertices);
        rotate_func(&mut clone.west_vertices);
        rotate_func(&mut clone.east_vertices);

        for _ in 0..(angle.to_degrees() / 90.0) as i32 {
            match axis {
                RotateAxis::X => {
                    std::mem::swap(&mut clone.up_vertices, &mut clone.south_vertices);
                    std::mem::swap(&mut clone.down_vertices, &mut clone.south_vertices);
                    std::mem::swap(&mut clone.north_vertices, &mut clone.down_vertices);
                }
                RotateAxis::Y => {
                    std::mem::swap(&mut clone.east_vertices, &mut clone.south_vertices);
                    std::mem::swap(&mut clone.north_vertices, &mut clone.east_vertices);
                    std::mem::swap(&mut clone.west_vertices, &mut clone.north_vertices);
                }
                RotateAxis::Z => {
                    std::mem::swap(&mut clone.up_vertices, &mut clone.west_vertices);
                    std::mem::swap(&mut clone.down_vertices, &mut clone.west_vertices);
                    std::mem::swap(&mut clone.east_vertices, &mut clone.down_vertices);
                }
            }
        }

        return clone;
    }

    fn read(&mut self,
        models_path: &str,
        content: &str,
        texture: &Texture,
        display_presets: &HashMap<String, ItemDisplayInfo>
    ) -> Result<(), String> {
        let model_info: ModelInfo = match serde_json::from_str(content) {
            Ok(info) => info,
            Err(err) => return Err(err.to_string())
        };

        let mut parent_info: Option<ModelInfo> = None;

        let mut used_textures: HashMap<String, TexCoords> = HashMap::new();

        // read texture if model have it
        if let Some(ref textures_info) = model_info.textures {
            used_textures = HashMap::with_capacity(textures_info.len());

            self.read_textures(&mut used_textures, &textures_info, texture);
        }

        // read parent model
        if let Some(ref parent_name) = model_info.parent {
            // generated 3d shape from texture
            if parent_name == "builtin/generated" {
                let error_coords = texture.get_error_coords();
                let tex_coords = used_textures.get("#layer0").unwrap_or(&error_coords).denormalized(texture.get_size());

                let (scale, mesh) = ModelsManager::create_shape_from_texture(texture,
                    tex_coords.minx as u32,
                    tex_coords.miny as u32,
                    tex_coords.get_size().x as u32,
                    tex_coords.get_size().y as u32
                );

                self.mesh.0 = scale;
                *self.mesh.1.borrow_mut() = mesh;
            }
            else {
                let parent_path = format!(r"{models_path}\{parent_name}.json");

                if let Ok(content) = std::fs::read_to_string(&parent_path) {
                    if let Ok(info) = serde_json::from_str::<ModelInfo>(&content) {
                        parent_info = Some(info);
                    };
                };
            }
        }

        // read default values
        self.ambient_occlusion = true;
        self.icon_coords = self.particle_coords;
        self.display_info = ItemDisplayInfo::DEFAULT;

        // read parent values if possible
        if let Some(ref parent) = parent_info {
            if let Some(ref elements) = parent.elements {
                self.read_mesh(&elements, &used_textures, texture.get_size());
            }

            if let Some(value) = parent.ambient_occlusion {
                self.ambient_occlusion = value;
            }

            if let Some(ref value) = parent.display {
                self.read_display_info(&value, display_presets);
            }
        }

        if let Some(ref elements) = model_info.elements {
            self.read_mesh(&elements, &used_textures, texture.get_size());
        }

        if let Some(value) = model_info.display {
            self.read_display_info(&value, display_presets);
        }

        if let Some(value) = model_info.ambient_occlusion {
            self.ambient_occlusion = value;
        }

        if let Some(ref icon) = model_info.item_icon {
            self.icon_coords = texture.get_coords(Self::remove_unnecessary_path(icon));
        }

        return Ok(());
    }

    fn read_mesh(&mut self,
        elements_info: &Vec<ElementInfo>,
        used_textures: &HashMap<String, TexCoords>,
        texture_size: Vec2
    ) {
        for element in elements_info {
            let from = Vec3::from_arr(element.from) * SCALE;
            let to = Vec3::from_arr(element.to) * SCALE;
            let size = to - from;
            let shade = element.shade.unwrap_or_else(|| true);

            let mut rotate_matrix = Matrix4::IDENTITY;
            let mut origin = Vec3::ZERO;
            let mut angle = 0.0;

            if let Some(ref info) = element.rotation && info.angle != 0.0 {
                angle = info.angle;

                origin = Vec3::from_arr(info.origin) * SCALE;

                match info.axis {
                    'x' => rotate_matrix.rotate(angle, 1.0, 0.0, 0.0),
                    'y' => rotate_matrix.rotate(angle, 0.0, 1.0, 0.0),
                    _ => rotate_matrix.rotate(-angle, 0.0, 0.0, 1.0),
                }
            }

            if let Some(face) = element.faces.get("up") && size.x != 0.0 && size.z != 0.0 {
                let vertices = self.get_vertices(&face.cullface);

                let mut vert1 = Vec3::new(0.0, 1.0, 1.0) * size + from;
                let mut vert2 = Vec3::new(1.0, 1.0, 1.0) * size + from;
                let mut vert3 = Vec3::new(1.0, 1.0, 0.0) * size + from;
                let mut vert4 = Vec3::new(0.0, 1.0, 0.0) * size + from;

                let mut normal = Vec3::new(0.0, 1.0, 0.0);

                let (tex1, tex2, tex3, tex4) = Self::get_tex_coords(used_textures, &face, texture_size);

                if angle != 0.0 {
                    Self::rotate_face(
                        &mut vert1, &mut vert2, &mut vert3, &mut vert4,
                        &mut normal, origin, &rotate_matrix
                    );
                }

                vertices.push(BlockItemVertices { vertices: vert1, normal: normal, uv: tex1, shade });
                vertices.push(BlockItemVertices { vertices: vert2, normal: normal, uv: tex2, shade });
                vertices.push(BlockItemVertices { vertices: vert3, normal: normal, uv: tex3, shade });
                vertices.push(BlockItemVertices { vertices: vert4, normal: normal, uv: tex4, shade });
            }

            if let Some(face) = element.faces.get("down") && size.x != 0.0 && size.z != 0.0 {
                let vertices = self.get_vertices(&face.cullface);

                let mut vert1 = Vec3::new(1.0, 0.0, 1.0) * size + from;
                let mut vert2 = Vec3::new(0.0, 0.0, 1.0) * size + from;
                let mut vert3 = Vec3::new(0.0, 0.0, 0.0) * size + from;
                let mut vert4 = Vec3::new(1.0, 0.0, 0.0) * size + from;

                let mut normal = Vec3::new(0.0, -1.0, 0.0);

                let (tex1, tex2, tex3, tex4) = Self::get_tex_coords(used_textures, &face, texture_size);

                if angle != 0.0 {
                    Self::rotate_face(
                        &mut vert1, &mut vert2, &mut vert3, &mut vert4,
                        &mut normal, origin, &rotate_matrix
                    );
                }

                vertices.push(BlockItemVertices { vertices: vert1, normal: normal, uv: tex1, shade });
                vertices.push(BlockItemVertices { vertices: vert2, normal: normal, uv: tex2, shade });
                vertices.push(BlockItemVertices { vertices: vert3, normal: normal, uv: tex3, shade });
                vertices.push(BlockItemVertices { vertices: vert4, normal: normal, uv: tex4, shade });
            }

            if let Some(face) = element.faces.get("north") && size.y != 0.0 && size.x != 0.0 {
                let vertices = self.get_vertices(&face.cullface);

                let mut vert1 = Vec3::new(1.0, 1.0, 0.0) * size + from;
                let mut vert2 = Vec3::new(1.0, 0.0, 0.0) * size + from;
                let mut vert3 = Vec3::new(0.0, 0.0, 0.0) * size + from;
                let mut vert4 = Vec3::new(0.0, 1.0, 0.0) * size + from;

                let mut normal = Vec3::new(0.0, 0.0, -1.0);

                let (tex1, tex2, tex3, tex4) = Self::get_tex_coords(used_textures, &face, texture_size);

                if angle != 0.0 {
                    Self::rotate_face(
                        &mut vert1, &mut vert2, &mut vert3, &mut vert4,
                        &mut normal, origin, &rotate_matrix
                    );
                }

                vertices.push(BlockItemVertices { vertices: vert1, normal: normal, uv: tex1, shade });
                vertices.push(BlockItemVertices { vertices: vert2, normal: normal, uv: tex2, shade });
                vertices.push(BlockItemVertices { vertices: vert3, normal: normal, uv: tex3, shade });
                vertices.push(BlockItemVertices { vertices: vert4, normal: normal, uv: tex4, shade });
            }

            if let Some(face) = element.faces.get("south") && size.y != 0.0 && size.x != 0.0 {
                let vertices = self.get_vertices(&face.cullface);

                let mut vert1 = Vec3::new(0.0, 1.0, 1.0) * size + from;
                let mut vert2 = Vec3::new(0.0, 0.0, 1.0) * size + from;
                let mut vert3 = Vec3::new(1.0, 0.0, 1.0) * size + from;
                let mut vert4 = Vec3::new(1.0, 1.0, 1.0) * size + from;

                let mut normal = Vec3::new(0.0, 0.0, 1.0);

                let (tex1, tex2, tex3, tex4) = Self::get_tex_coords(used_textures, &face, texture_size);

                if angle != 0.0 {
                    Self::rotate_face(
                        &mut vert1, &mut vert2, &mut vert3, &mut vert4,
                        &mut normal, origin, &rotate_matrix
                    );
                }

                vertices.push(BlockItemVertices { vertices: vert1, normal: normal, uv: tex1, shade });
                vertices.push(BlockItemVertices { vertices: vert2, normal: normal, uv: tex2, shade });
                vertices.push(BlockItemVertices { vertices: vert3, normal: normal, uv: tex3, shade });
                vertices.push(BlockItemVertices { vertices: vert4, normal: normal, uv: tex4, shade });
            }

            if let Some(face) = element.faces.get("west") && size.y != 0.0 && size.z != 0.0 {
                let vertices = self.get_vertices(&face.cullface);

                let mut vert1 = Vec3::new(0.0, 1.0, 0.0) * size + from;
                let mut vert2 = Vec3::new(0.0, 0.0, 0.0) * size + from;
                let mut vert3 = Vec3::new(0.0, 0.0, 1.0) * size + from;
                let mut vert4 = Vec3::new(0.0, 1.0, 1.0) * size + from;

                let mut normal = Vec3::new(-1.0, 0.0, 0.0);

                let (tex1, tex2, tex3, tex4) = Self::get_tex_coords(used_textures, &face, texture_size);

                if angle != 0.0 {
                    Self::rotate_face(
                        &mut vert1, &mut vert2, &mut vert3, &mut vert4,
                        &mut normal, origin, &rotate_matrix
                    );
                }

                vertices.push(BlockItemVertices { vertices: vert1, normal: normal, uv: tex1, shade });
                vertices.push(BlockItemVertices { vertices: vert2, normal: normal, uv: tex2, shade });
                vertices.push(BlockItemVertices { vertices: vert3, normal: normal, uv: tex3, shade });
                vertices.push(BlockItemVertices { vertices: vert4, normal: normal, uv: tex4, shade });
            }

            if let Some(face) = element.faces.get("east") && size.y != 0.0 && size.z != 0.0 {
                let vertices = self.get_vertices(&face.cullface);

                let mut vert1 = Vec3::new(1.0, 1.0, 1.0) * size + from;
                let mut vert2 = Vec3::new(1.0, 0.0, 1.0) * size + from;
                let mut vert3 = Vec3::new(1.0, 0.0, 0.0) * size + from;
                let mut vert4 = Vec3::new(1.0, 1.0, 0.0) * size + from;

                let mut normal = Vec3::new(1.0, 0.0, 0.0);

                let (tex1, tex2, tex3, tex4) = Self::get_tex_coords(used_textures, &face, texture_size);

                if angle != 0.0 {
                    Self::rotate_face(
                        &mut vert1, &mut vert2, &mut vert3, &mut vert4,
                        &mut normal, origin, &rotate_matrix
                    );
                }

                vertices.push(BlockItemVertices { vertices: vert1, normal: normal, uv: tex1, shade });
                vertices.push(BlockItemVertices { vertices: vert2, normal: normal, uv: tex2, shade });
                vertices.push(BlockItemVertices { vertices: vert3, normal: normal, uv: tex3, shade });
                vertices.push(BlockItemVertices { vertices: vert4, normal: normal, uv: tex4, shade });
            }
        }
    }

    fn get_vertices(&mut self, face: &Option<String>) -> &mut Vec<BlockItemVertices> {
        if let Some(face) = face {
            return match face.as_str() {
                "up" => &mut self.up_vertices,
                "down" => &mut self.down_vertices,
                "north" => &mut self.north_vertices,
                "south" => &mut self.south_vertices,
                "west" => &mut self.west_vertices,
                "east" => &mut self.east_vertices,
                _ => &mut self.nothing_vertices,
            }
        }

        return &mut self.nothing_vertices;
    }

    fn read_textures(&mut self,
        used_textures: &mut HashMap<String, TexCoords>,
        textures_info: &HashMap<String, String>,
        texture: &Texture
    ) {
        // add missing (error texture)
        used_textures.insert("#missing".to_string(), texture.get_coords("error_404"));

        // set error particle texture
        self.particle_coords = texture.get_coords("error_404");

        for (tex_alias, tex_path) in textures_info {
            let coords = texture.get_coords(Self::remove_unnecessary_path(&tex_path));

            // load particle texture
            if tex_alias == "particle" {
                self.particle_coords = coords;
            }
            else if tex_alias == "$side" {
                used_textures.insert("#north".to_string(), coords);
                used_textures.insert("#south".to_string(), coords);
                used_textures.insert("#west".to_string(), coords);
                used_textures.insert("#east".to_string(), coords);
            }
            else if tex_alias == "$all" {
                used_textures.insert("#up".to_string(), coords);
                used_textures.insert("#down".to_string(), coords);
                used_textures.insert("#north".to_string(), coords);
                used_textures.insert("#south".to_string(), coords);
                used_textures.insert("#west".to_string(), coords);
                used_textures.insert("#east".to_string(), coords);
            }
            else {
                used_textures.insert(format!("#{tex_alias}"), coords);
            }
        }
    }

    fn read_display_info(&mut self,
        display_info: &DisplayTypesInfo,
        display_presets: &HashMap<String, ItemDisplayInfo>
    ) {
        if let DisplayTypesInfo::Custom(infos) = display_info {
            let firstperson_display = if let Some(ref preset_info) = infos.firstperson {
                Transform::from(
                    Vec3::from_arr(preset_info.position),
                    Vec3::from_arr(preset_info.rotation),
                    Vec3::from_arr(preset_info.scale),
                )
            } else { ItemDisplayInfo::DEFAULT.firstperson };

            let ground_display = if let Some(ref preset_info) = infos.ground {
                Transform::from(
                    Vec3::from_arr(preset_info.position),
                    Vec3::from_arr(preset_info.rotation),
                    Vec3::from_arr(preset_info.scale),
                )
            } else { ItemDisplayInfo::DEFAULT.ground };

            self.display_info = ItemDisplayInfo {
                firstperson: firstperson_display,
                ground: ground_display
            };
        }
        else if let DisplayTypesInfo::Preset(preset_name) = display_info {
            if let Some(preset) = display_presets.get(preset_name) {
                self.display_info = preset.clone();
            }
        }
    }

    fn get_tex_coords(
        used_textures: &HashMap<String, TexCoords>,
        face_info: &FaceInfo,
        texture_size: Vec2
    ) -> (Vec2, Vec2, Vec2, Vec2) {
        let tex_coords = used_textures.get(&face_info.texture_name)
            .unwrap_or_else(|| used_textures.get("#missing").unwrap()).denormalized(texture_size);


        let tex_size = tex_coords.get_size();

        let tex_quad_start = Vec2::new(
            tex_coords.minx + (tex_size.x * (face_info.uv[0] as f32 / TEXTURE_NORMALIZE_FACTOR)),
            tex_coords.miny + (tex_size.y * (face_info.uv[1] as f32 / TEXTURE_NORMALIZE_FACTOR))
        );

        let tex_quad_end = Vec2::new(
            tex_coords.minx + (tex_size.x * face_info.uv[2] as f32 / TEXTURE_NORMALIZE_FACTOR),
            tex_coords.miny + (tex_size.y * face_info.uv[3] as f32 / TEXTURE_NORMALIZE_FACTOR),
        );

        return (
            Vec2::new(tex_quad_start.x, tex_quad_start.y) / texture_size,
            Vec2::new(tex_quad_start.x, tex_quad_end.y) / texture_size,
            Vec2::new(tex_quad_end.x, tex_quad_end.y) / texture_size,
            Vec2::new(tex_quad_end.x, tex_quad_start.y) / texture_size
        );
    }

    fn rotate_face(
        vert1: &mut Vec3, vert2: &mut Vec3, vert3: &mut Vec3, vert4: &mut Vec3,
        normal: &mut Vec3, origin: Vec3, rotate_matrix: &Matrix4
    ) {
        *vert1 = Vec3::from4(Vec4::from3(*vert1 - origin, 1.0) * *rotate_matrix) + origin;
        *vert2 = Vec3::from4(Vec4::from3(*vert2 - origin, 1.0) * *rotate_matrix) + origin;
        *vert3 = Vec3::from4(Vec4::from3(*vert3 - origin, 1.0) * *rotate_matrix) + origin;
        *vert4 = Vec3::from4(Vec4::from3(*vert4 - origin, 1.0) * *rotate_matrix) + origin;

        *normal = (Vec3::from4(Vec4::from3(*normal, 1.0) * *rotate_matrix)).normalized();
    }

    fn remove_unnecessary_path(path: &String) -> &str {
        let mut slice = &path[..];

        // remove "assets:"
        if let Some(index) = path.chars().position(|c| c == ':') {
            if index + 1 >= path.len() {
                return "error_404";
            }

            slice = &path[index + 1..];
        }

        if slice.starts_with("blocks/") {
            return &slice["blocks/".len()..];
        }
        else if slice.starts_with("items/") {
            return &slice["items/".len()..];
        }

        return "error_404";
    }
}

#[derive(Deserialize)]
struct ModelInfo {
    #[serde(rename = "itemIcon")]
    item_icon: Option<String>,
    parent: Option<String>,
    textures: Option<HashMap<String, String>>,

    #[serde(rename = "ambientOcclusion")]
    ambient_occlusion: Option<bool>,

    elements: Option<Vec<ElementInfo>>,

    display: Option<DisplayTypesInfo>,
}

#[derive(Deserialize)]
struct ElementInfo {
    from: [f32; 3],
    to: [f32; 3],
    shade: Option<bool>,
    rotation: Option<RotateInfo>,
    faces: HashMap<String, FaceInfo>,
}

#[derive(Deserialize)]
struct RotateInfo {
    angle: f32,
    axis: char,
    origin: [f32; 3],
}

#[derive(Deserialize)]
struct FaceInfo {
    uv: [f32; 4],

    #[serde(rename = "texture")]
    texture_name: String,
    cullface: Option<String>,
}

#[derive(Deserialize)]
struct TransformDisplayInfo {
    position: [f32; 3],
    rotation: [f32; 3],
    scale: [f32; 3],
}

#[derive(Deserialize)]
struct CustomDisplayInfo {
    firstperson: Option<TransformDisplayInfo>,
    ground: Option<TransformDisplayInfo>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum DisplayTypesInfo {
    Preset(String),
    Custom(CustomDisplayInfo)
}
