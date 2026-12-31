use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    math::{self, Color3b, Color4b, KeyFrame, Vec2, Vec2i, Vec3},
    render::{
        GlobalRenderer, Material, Mesh, core::gpu_buffer::{BufferFlags, BufferResizeMode},
        vertices_data::{CLOUDS_VERTICES, CUBE_INDICES, CloudsVertices},
    },
    resources::ResourcesManager,
};


pub struct Clouds {
    pub color: Color3b,
    pub distance: f32,
    pub fog_density: f32,

    color_gradient: KeyFrame<Color3b>,

    instance_data: Vec<CloudsVertices>,
    renderer: Option<(Mesh, Rc<RefCell<Material>>)>,

    clouds_chunk: Vec2i,

    first_time: bool,

    image_data: Vec<u8>,
    image_width: u32,
    image_height: u32,
}

impl Clouds {
    const CLOUDS_SIZE: f32 = 12.0;
    const CLOUDS_CHUNK_SIZE: f32 = 12.0;

    pub fn new() -> Self {
        Self {
            color: Color3b::BLACK,
            distance: 1.0 / Self::CLOUDS_SIZE / 64.0,
            fog_density: 16.0,

            color_gradient: KeyFrame::new(|current, next, factor| Color3b::mix(current, next, factor)),

            instance_data: Vec::new(),
            renderer: None,

            clouds_chunk: Vec2i::ZERO,

            first_time: true,

            image_data: Vec::new(),
            image_width: 0,
            image_height: 0,
        }
    }

    pub fn start(&mut self, resources: &ResourcesManager, global_renderer: &mut GlobalRenderer) {
        let (mut mesh, material) = global_renderer.create_mesh_and_get_material("clouds");
        mesh.set(&CLOUDS_VERTICES, &CUBE_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);
        mesh.create_instance_buffer(size_of::<CloudsVertices>() * 64, None, BufferFlags::VRAM | BufferFlags::RARE_UPDATE);
        self.renderer = Some((mesh, material));


        let image = resources.read_texture("misc/clouds.png");

        self.image_width = image.width();
        self.image_height = image.height();
        self.image_data = image.into_rgba8().into_raw();

        self.color_gradient.set_frames(vec![
            (0.0, Color3b::hex(0xFFFFFF)),
            (12000.0, Color3b::hex(0xFFFFFF)),
            (14000.0, Color3b::hex(0x0E0F18)),
            (22000.0, Color3b::hex(0x0E0F18)),
            (24000.0, Color3b::hex(0xFFFFFF)),
        ]);
    }

    pub fn tick(&mut self, player_pos: Vec3, cycle_tick: u32) {
        let last_clouds_chunk = self.clouds_chunk;
        self.clouds_chunk = Self::get_clouds_chunk(player_pos);

        self.color_gradient.update(cycle_tick as f32);
        self.color = self.color_gradient.get_value();

        // avoid update every frame
        if self.clouds_chunk == last_clouds_chunk && !self.first_time {
            return
        }

        self.first_time = false;
        self.instance_data.clear();


        let c = (64.0 * Self::CLOUDS_SIZE / (Self::CLOUDS_SIZE)).ceil() as i32;


        // cast image pixels [u8] to [Color4b]
        let (prefix, colors, suffix) = unsafe { self.image_data.align_to::<Color4b>() };

        // check if cast is valid
        assert!(prefix.is_empty() && suffix.is_empty(), "Cannot cast images pixels [u8] to [Color4b]");

        let start = self.clouds_chunk - c;
        let end = self.clouds_chunk + c;

        for x in start.x..=end.x {
            for z in start.y..=end.y {
                let mut norm_x = (x.abs() % self.image_width as i32) as u32;
                let mut norm_z = (z.abs() % self.image_height as i32) as u32;

                // invert range (0 - 16) to (16 - 0) if x or z is < that 0
                norm_x = if x < 0 { if norm_x == 0 { 0 } else { self.image_width - norm_x } } else { norm_x };
                norm_z = if z < 0 { if norm_z == 0 { 0 } else { self.image_height - norm_z } } else { norm_z };

                // if pixel is transparent then we not draw it
                if colors[math::get_pixel_index(self.image_width, norm_x, norm_z)].a == 0 { continue }


                let cullface = self.get_clouds_cullface(&colors, norm_x, norm_z);
                let position = Vec2::new(x as f32, z as f32) * Self::CLOUDS_SIZE;

                self.instance_data.push(CloudsVertices {
                    position,
                    cullface,
                });
            }
        }

        // update instances data
        self.renderer.as_mut().unwrap().0.update_instance_buffer(&self.instance_data, BufferResizeMode::Discard);
    }

    pub fn draw(&mut self, renderer: &mut GlobalRenderer) {
        let (mesh, material) = self.renderer.as_mut().unwrap();

        renderer.draw_instanced(&mesh, &mut material.borrow_mut(), self.instance_data.len());
    }

    fn get_clouds_chunk(global_coords: Vec3) -> Vec2i {
        Vec2i {
            x: (global_coords.x / Self::CLOUDS_SIZE).floor() as i32,
            y: (global_coords.z / Self::CLOUDS_SIZE).floor() as i32,
        }
    }

    fn get_clouds_cullface(&self, data: &[Color4b], x: u32, z: u32) -> u8 {
        let mut cullface: u8 = 0b00000011;

        const NORTH_FLAG: u8 = 1 << 2;
        const SOUTH_FLAG: u8 = 1 << 3;
        const WEST_FLAG: u8 = 1 << 4;
        const EAST_FLAG: u8 = 1 << 5;

        if z > 0 { cullface |= ((data[math::get_pixel_index(self.image_width, x, z - 1)].a == 0) as u8) << 2 }
        else if z == 0 { cullface |= NORTH_FLAG }

        if z < self.image_height - 1 { cullface |= ((data[math::get_pixel_index(self.image_width, x, z + 1)].a == 0) as u8) << 3 }
        else if z == self.image_height -1 { cullface |= SOUTH_FLAG }

        if x > 0 {cullface |= ((data[math::get_pixel_index(self.image_width, x - 1, z)].a == 0) as u8) << 4 }
        else if x == 0 { cullface |= WEST_FLAG }

        if x < self.image_width - 1 { cullface |= ((data[math::get_pixel_index(self.image_width, x + 1, z)].a == 0) as u8) << 5 }
        else if x == self.image_width -1 { cullface |= EAST_FLAG }

        return cullface;
    }
}
