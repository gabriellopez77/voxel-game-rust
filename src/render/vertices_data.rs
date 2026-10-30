use crate::math::*;
use crate::resources::TexCoords;


pub const SPRITES_INDICES: [u32; 6] = [ 0, 1, 2, 2, 3, 0 ];

pub const SPRITES_VERTICES: [f32; 16] = [
    1.0, 1.0,  1.0, 1.0, // top right
    1.0, 0.0,  1.0, 0.0, // bottom right
    0.0, 0.0,  0.0, 0.0, // bottom left
    0.0, 1.0,  0.0, 1.0, // top left
];

pub const CENTER_SPRITES_VERTICES: [f32; 20] = [
     0.5,  0.5,  0.0,   1.0, 1.0, // bottom right
     0.5, -0.5,  0.0,   1.0, 0.0, // top right
    -0.5, -0.5,  0.0,   0.0, 0.0, // top left
    -0.5,  0.5,  0.0,   0.0, 1.0, // bottom left
];

pub const PARTICLES_VERTICES: [f32; 20] = [
    0.0,  0.5,  0.5,   1.0, 0.0, // bottom right
    0.0,  0.5, -0.5,   0.0, 0.0, // top right
    0.0, -0.5, -0.5,   0.0, 1.0, // top left
    0.0, -0.5,  0.5,   1.0, 1.0, // bottom left
];



pub const OUTLINE_CUBE_INDICES: [u32; 24] = [
	0,  1,  2,  3,  4,  5,  6,  7,
	8,  9,  10, 11, 12, 13, 14, 15,
	16, 17, 18, 19, 20, 21, 22, 23,
];

pub const OUTLINE_CUBE_VERTICES: [i8; 72] = [
	 0, 0, 0,   1, 0, 0,
	 1, 0, 0,   1, 1, 0,
	 1, 1, 0,   0, 1, 0,
	 0, 1, 0,   0, 0, 0,

	 0, 0, 0,   0, 0, 1,
	 0, 0, 1,   0, 1, 1,
	 0, 1, 1,   0, 1, 0,
	 1, 0, 0,   1, 0, 1,

	 1, 0, 1,   1, 1, 1,
	 1, 1, 1,   1, 1, 0,
	 0, 0, 1,   1, 0, 1,
	 0, 1, 1,   1, 1, 1,
];


pub const CUBE_INDICES: [u32; 36] = [
    0,  1,  3,  1,  2,  3, // up
    4,  5,  7,  5,  6,  7, // down
    8,  9,  11, 9,  10, 11, // south
    12, 13, 15, 13, 14, 15, // north
    16, 17, 19, 17, 18, 19, // west
    20, 21, 23, 21, 22, 23, // east
];

// vertices, normal
pub const CUBE_VERTICES: [i8; 144] = [
    // up
    1, 1, 0,   0, 1, 0,
    0, 1, 0,   0, 1, 0,
    0, 1, 1,   0, 1, 0,
    1, 1, 1,   0, 1, 0,

    // down
    1, 0, 1,   0, -1, 0,
    0, 0, 1,   0, -1, 0,
    0, 0, 0,   0, -1, 0,
    1, 0, 0,   0, -1, 0,

    // south
    0, 1, 1,   0, 0, 1,
    0, 0, 1,   0, 0, 1,
    1, 0, 1,   0, 0, 1,
    1, 1, 1,   0, 0, 1,

    // north
    1, 1, 0,   0, 0, -1,
    1, 0, 0,   0, 0, -1,
    0, 0, 0,   0, 0, -1,
    0, 1, 0,   0, 0, -1,

    // west
    0, 1, 0,  -1, 0, 0,
    0, 0, 0,  -1, 0, 0,
    0, 0, 1,  -1, 0, 0,
    0, 1, 1,  -1, 0, 0,

    // east
    1, 1, 1,   1, 0, 0,
    1, 0, 1,   1, 0, 0,
    1, 0, 0,   1, 0, 0,
    1, 1, 0,   1, 0, 0,
];

// vertices, normal, face id
pub const CLOUDS_VERTICES: [i8; 168] = [
    // up
    1, 1, 0,   0, 1, 0,   0,
    0, 1, 0,   0, 1, 0,   0,
    0, 1, 1,   0, 1, 0,   0,
    1, 1, 1,   0, 1, 0,   0,

    // down
    1, 0, 1,   0, -1, 0,  1,
    0, 0, 1,   0, -1, 0,  1,
    0, 0, 0,   0, -1, 0,  1,
    1, 0, 0,   0, -1, 0,  1,

    // north
    1, 1, 0,   0, 0, -1,  2,
    1, 0, 0,   0, 0, -1,  2,
    0, 0, 0,   0, 0, -1,  2,
    0, 1, 0,   0, 0, -1,  2,

    // south
    0, 1, 1,   0, 0, 1,   3,
    0, 0, 1,   0, 0, 1,   3,
    1, 0, 1,   0, 0, 1,   3,
    1, 1, 1,   0, 0, 1,   3,

    // west
    0, 1, 0,  -1, 0, 0,   4,
    0, 0, 0,  -1, 0, 0,   4,
    0, 0, 1,  -1, 0, 0,   4,
    0, 1, 1,  -1, 0, 0,   4,

    // east
    1, 1, 1,   1, 0, 0,   5,
    1, 0, 1,   1, 0, 0,   5,
    1, 0, 0,   1, 0, 0,   5,
    1, 1, 0,   1, 0, 0,   5,
];

// vertices, normal, face id
pub const ENTITIES_CUBES_VERTICES: [f32; 216] = [
    // up
    1.0,  1.0,  0.0,    0.0,  1.0,  0.0,    0.0, 0.0,    0.0,
    0.0,  1.0,  0.0,    0.0,  1.0,  0.0,    0.0, 1.0,    0.0,
    0.0,  1.0,  1.0,    0.0,  1.0,  0.0,    1.0, 1.0,    0.0,
    1.0,  1.0,  1.0,    0.0,  1.0,  0.0,    1.0, 0.0,    0.0,

    // down
    1.0,  0.0,  1.0,    0.0, -1.0,  0.0,    0.0, 0.0,    1.0,
    0.0,  0.0,  1.0,    0.0, -1.0,  0.0,    0.0, 1.0,    1.0,
    0.0,  0.0,  0.0,    0.0, -1.0,  0.0,    1.0, 1.0,    1.0,
    1.0,  0.0,  0.0,    0.0, -1.0,  0.0,    1.0, 0.0,    1.0,

    // south
    0.0,  1.0,  1.0,    0.0,  0.0,  1.0,    0.0, 0.0,    2.0,
    0.0,  0.0,  1.0,    0.0,  0.0,  1.0,    0.0, 1.0,    2.0,
    1.0,  0.0,  1.0,    0.0,  0.0,  1.0,    1.0, 1.0,    2.0,
    1.0,  1.0,  1.0,    0.0,  0.0,  1.0,    1.0, 0.0,    2.0,

    // north
    1.0,  1.0,  0.0,    0.0,  0.0, -1.0,    0.0, 0.0,    3.0,
    1.0,  0.0,  0.0,    0.0,  0.0, -1.0,    0.0, 1.0,    3.0,
    0.0,  0.0,  0.0,    0.0,  0.0, -1.0,    1.0, 1.0,    3.0,
    0.0,  1.0,  0.0,    0.0,  0.0, -1.0,    1.0, 0.0,    3.0,

    // west
    0.0,  1.0,  0.0,   -1.0,  0.0,  0.0,    0.0, 0.0,    4.0,
    0.0,  0.0,  0.0,   -1.0,  0.0,  0.0,    0.0, 1.0,    4.0,
    0.0,  0.0,  1.0,   -1.0,  0.0,  0.0,    1.0, 1.0,    4.0,
    0.0,  1.0,  1.0,   -1.0,  0.0,  0.0,    1.0, 0.0,    4.0,

    // east
    1.0,  1.0,  1.0,    1.0,  0.0,  0.0,    0.0, 0.0,    5.0,
    1.0,  0.0,  1.0,    1.0,  0.0,  0.0,    0.0, 1.0,    5.0,
    1.0,  0.0,  0.0,    1.0,  0.0,  0.0,    1.0, 1.0,    5.0,
    1.0,  1.0,  0.0,    1.0,  0.0,  0.0,    1.0, 0.0,    5.0,
];


#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
pub struct AlignedMatrix(pub Matrix4);

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
pub struct AlignedVec3(pub Vec3);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GlobalUboData {
    // ui
    pub ui_proj: AlignedMatrix,
    pub ui_pixel_scale: f32,

    // global camera
    pub cam_proj: AlignedMatrix,
    pub cam_view: AlignedMatrix,
    pub cam_viewproj: AlignedMatrix,
    pub cam_view_no_translate: AlignedMatrix,

    // first person
    pub first_person_proj: AlignedMatrix,

    // world
    pub sun_azimuty_color: AlignedVec3,
    pub sky_color: AlignedVec3,
    pub light_color: AlignedVec3,
    pub darkness_color: AlignedVec3,
    pub ambient_color: AlignedVec3,

    // clouds
    pub clouds_color: AlignedVec3,
    pub clouds_distance: f32,
    pub clouds_fog_density: f32,

    // fog
    pub fog_color: AlignedVec3,
    pub fog_distance: f32,
    pub fog_density: f32,
    pub fog_enable: u32,

    pub render_distance: f32,
}


#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpritesVertices {
    pub position: Vec2i16,
    pub size: Vec2i16,
    pub uv: TexCoords,
    pub color: Color4b,
    pub texture_idx: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextVertices {
    pub position: Vec2i16,
    pub size: Vec2u8,
    pub uv: TexCoords,
    pub advance: Vec2i16,
    pub color: Color3b,
}


#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChunkVertices {
    pub vertices: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub light: u8,

    /// 00000011 = ao level
    /// 00000100 = shade flag
    pub flags: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockItemVertices {
    pub vertices: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub shade: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloudsVertices {
    pub position: Vec2,
    pub cullface: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkyBodiesVertices {
    pub matrix: Matrix4,
    pub uv: TexCoords,
    pub color: Vec4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParticlesVertices {
    pub position: Vec3,
    pub scale: Vec3,
    pub rotation: Vec3,
    pub uv: TexCoords,
    pub light_levels: u8,
    pub texture_idx: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EntitiesCubesVertices {
    pub up_tex_coords: TexCoords,
    pub down_tex_coords: TexCoords,
    pub south_tex_coords: TexCoords,
    pub north_tex_coords: TexCoords,
    pub west_tex_coords: TexCoords,
    pub east_tex_coords: TexCoords,

    pub color: Color4b,
    pub texture_idx: u32,
    pub light_levels: u8,

    pub local_matrix: Matrix4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutlineCubeVertices {
    pub position: Vec3,
    pub size: Vec3,
    pub color: Color4b,
}
