use std::cell::RefCell;
use std::rc::Rc;

use crate::resources::ResourcesManager;
use crate::math::{self, Color3b, KeyFrame, Matrix4, Vec3};
use crate::render::{GlobalRenderer, Material, Mesh};
use crate::render::core::raw_buffer::BufferFlags;
use crate::world::Chunk;
use crate::world::player::Camera;
use crate::world::sky::{Clouds, SkyBodies};


pub struct Sky {
    renderer: Option<(Mesh, Rc<RefCell<Material>>)>,
    sun_azimuty_material: Option<Rc<RefCell<Material>>>,

    sky_bodies: SkyBodies,
    pub clouds: Clouds,

    pub fog_enabled: i32,
    pub fog_norm_distance: f32,
    pub fog_distance: f32,
    pub fog_density: f32,
    pub fog_color: Color3b,
    pub sky_color: Color3b,

    pub light_color: Color3b,
    pub darkness_color: Color3b,
    pub ambient_color: Color3b,

    pub sun_azimuty_color: Color3b,

    sky_color_gradient: KeyFrame<Color3b>,
    fog_color_gradient: KeyFrame<Color3b>,

    ambient_color_gradient: KeyFrame<Color3b>,

    sun_azimuty_rotate_gradient: KeyFrame<f32>,
    sun_azimuty_alpha_gradient: KeyFrame<f32>,


    time: f32,

    underwater_fog_distance: f32,
    underwater_fog_density: f32,
    underwater_fog_color: Color3b,
}

impl Sky {
    pub const MINUTES_SCALE: f32 = 60.0;
    pub const HOURS_SCALE: f32 = 24.0;

    pub const CYCLE_TIME: f32 = Self::MINUTES_SCALE * Self::HOURS_SCALE;
    pub const TIME_MORNING: f32 = Self::MINUTES_SCALE * 6.0 + 30.0; // 6:30

    pub fn new() -> Self {
        Self {
            renderer: None,
            sun_azimuty_material: None,

            sky_bodies: SkyBodies::new(),
            clouds: Clouds::new(),

            fog_enabled: 0,
            fog_norm_distance: 0.0,
            fog_distance: 0.0,
            fog_density: 0.0,
            fog_color: Color3b::BLACK,
            sky_color: Color3b::BLACK,

            light_color: Color3b::BLACK,
            darkness_color: Color3b::BLACK,
            ambient_color: Color3b::BLACK,

            sun_azimuty_color: Color3b::new(201, 68, 56),

            sky_color_gradient: KeyFrame::new(|factor, current, next| {
                let r = current.r as f32 + (next.r as f32 - current.r as f32) * factor;
                let g = current.g as f32 + (next.g as f32 - current.g as f32) * factor;
                let b = current.b as f32 + (next.b as f32 - current.b as f32) * factor;

                return Color3b::new(r as u8, g as u8, b as u8);
            }),

            fog_color_gradient: KeyFrame::new(|factor, current, next| {
                let r = current.r as f32 + (next.r as f32 - current.r as f32) * factor;
                let g = current.g as f32 + (next.g as f32 - current.g as f32) * factor;
                let b = current.b as f32 + (next.b as f32 - current.b as f32) * factor;

                return Color3b::new(r as u8, g as u8, b as u8);
            }),

            ambient_color_gradient: KeyFrame::new(|factor, current, next| {
                let r = current.r as f32 + (next.r as f32 - current.r as f32) * factor;
                let g = current.g as f32 + (next.g as f32 - current.g as f32) * factor;
                let b = current.b as f32 + (next.b as f32 - current.b as f32) * factor;

                return Color3b::new(r as u8, g as u8, b as u8);
            }),

            sun_azimuty_rotate_gradient: KeyFrame::new(|factor, current, next| {
                return math::lerp(current, next, factor);
            }),

            sun_azimuty_alpha_gradient: KeyFrame::new(|factor, current, next| {
                return math::lerp(current, next, factor);
            }),

            time: Self::get_time_from(8.0, 30.0),

            underwater_fog_distance: 0.5,
            underwater_fog_density: 1.0,
            underwater_fog_color: Color3b::new(24, 106, 178),
        }
    }

    pub fn get_time_from(minutes: f32, seconds: f32) -> f32 { minutes * Self::MINUTES_SCALE + seconds }

    pub fn get_time(&self) -> f32 { self.time }
    pub fn get_time_minutes(&self) -> f32 { (self.time / Self::MINUTES_SCALE).floor() }
    pub fn get_time_seconds(&self) -> f32 { self.time - self.get_time_minutes() * Self::MINUTES_SCALE }

    pub fn start(&mut self, resources_manager: &ResourcesManager, global_renderer: &mut GlobalRenderer) {
        let (vertices, indices) = ResourcesManager::gen_sphere(16.0, 16.0);

        let (mut mesh, material) = global_renderer.create_mesh_and_get_material("sky/dome");
        mesh.set(&vertices, &indices, BufferFlags::VRAM | BufferFlags::ONCE);

        self.renderer = Some((mesh, material));
        self.sun_azimuty_material = Some(global_renderer.get_material("sky/sunAzimuty"));


        self.sky_bodies.start(resources_manager, global_renderer);
        self.clouds.start(resources_manager, global_renderer);

        self.sky_color_gradient.set_frames(vec![
            (Self::get_time_from(00.0, 00.0), Color3b::from_hex(0x010003)),
            (Self::get_time_from(04.0, 30.0), Color3b::from_hex(0x010003)),
            (Self::get_time_from(06.0, 00.0), Color3b::from_hex(0x4396FF)),
            (Self::get_time_from(17.0, 20.0), Color3b::from_hex(0x4396FF)),
            (Self::get_time_from(18.0, 40.0), Color3b::from_hex(0x020203)),
            (Self::get_time_from(24.0, 00.0), Color3b::from_hex(0x020203)),
        ]);

        self.fog_color_gradient.set_frames(vec![
            (Self::get_time_from(00.0, 00.0), Color3b::from_hex(0x010E22)),
            (Self::get_time_from(04.0, 30.0), Color3b::from_hex(0x010E22)),
            (Self::get_time_from(06.0, 00.0), Color3b::from_hex(0xD9CCC3)),
            (Self::get_time_from(07.0, 00.0), Color3b::from_hex(0xA7D1FF)),
            (Self::get_time_from(17.0, 00.0), Color3b::from_hex(0xA7D1FF)),
            (Self::get_time_from(18.0, 20.0), Color3b::from_hex(0x415066)),
            (Self::get_time_from(19.0, 00.0), Color3b::from_hex(0x010E22)),
            (Self::get_time_from(24.0, 00.0), Color3b::from_hex(0x010E22)),
        ]);

        self.ambient_color_gradient.set_frames(vec![
            (Self::get_time_from(00.0, 00.0), Color3b::from_hex(0x2A2A47)),
            (Self::get_time_from(05.0, 00.0), Color3b::from_hex(0x2A2A47)),
            (Self::get_time_from(07.0, 00.0), Color3b::from_hex(0xFFFFFF)),
            (Self::get_time_from(17.0, 30.0), Color3b::from_hex(0xFFFFFF)),
            (Self::get_time_from(18.0, 40.0), Color3b::from_hex(0x2A2A47)),
            (Self::get_time_from(24.0, 00.0), Color3b::from_hex(0x2A2A47)),
        ]);

        self.sun_azimuty_rotate_gradient.set_frames(vec![
            (Self::get_time_from(00.0, 00.0), 00.0),
            (Self::get_time_from(04.0, 00.0), 00.0),
            (Self::get_time_from(05.0, 30.0), 22.5),
            (Self::get_time_from(06.0, 30.0), 22.5),
            (Self::get_time_from(07.0, 00.0), 00.0),
            (Self::get_time_from(16.0, 00.0), 00.0),
            (Self::get_time_from(16.0, 30.0), -22.5),
            (Self::get_time_from(18.0, 00.0), -22.5),
            (Self::get_time_from(19.0, 30.0), 00.0),
        ]);

        self.sun_azimuty_alpha_gradient.set_frames(vec![
            (Self::get_time_from(00.0, 00.0), 00.0),
            (Self::get_time_from(04.0, 00.0), 00.0),
            (Self::get_time_from(05.0, 00.0), 00.75),
            (Self::get_time_from(06.0, 00.0), 00.75),
            (Self::get_time_from(06.0, 50.0), 00.0),
            (Self::get_time_from(16.0, 50.0), 00.0),
            (Self::get_time_from(17.0, 50.0), 00.75),
            (Self::get_time_from(18.0, 00.0), 00.75),
            (Self::get_time_from(19.0, 20.0), 00.0),
        ]);


        self.set_fog(true);
        self.set_sky_color(self.sky_color_gradient.get(0.0));
        self.set_fog_color(self.fog_color_gradient.get(0.0));

        self.light_color = Color3b::new(255, 255, 255);
        self.darkness_color = Color3b::new(24, 24, 24);
        self.ambient_color = Color3b::new(255, 0, 0);
    }

    pub fn update(&mut self, dt: f32, camera: &Camera, render_distance: i32) {
        self.time += dt;

        if self.time > Self::CYCLE_TIME { self.time = 0.0 }

        self.ambient_color = self.ambient_color_gradient.get(self.time);

        self.sky_bodies.update(self.time);
        self.clouds.update(camera.get_pos(), self.time);

        if camera.is_underwater {
            self.set_sky_color(self.underwater_fog_color);
            self.set_fog_color(self.underwater_fog_color);
            self.set_fog_distance(self.underwater_fog_distance);
            self.set_fog_density(self.underwater_fog_density);
        }
        else {
            self.set_sky_color(self.sky_color_gradient.get(self.time));
            self.set_fog_color(self.fog_color_gradient.get(self.time));
            self.set_fog_distance(render_distance as f32 - 0.5);
            self.set_fog_density(16.0);

            //if self.time > Self::get_time_from(17.0, 0.0) {
            //    let dot = camera.get_dir().dot(Vec3::dir_from_rotation(Vec2::new(180.0, 0.0))).clamp(0.0, 1.0);

            //    println!("dot: {dot}");
            //    self.set_fog_color(Color3b::denormalize(Vec3::lerp(
            //        self.fog_color.normalized(),
            //        self.sun_azimuty_color.normalized(),
            //        (dot * self.sun_azimuty_alpha_gradient.get(self.time)).min(0.25)
            //    )));
            //}
        }

        self.sun_azimuty_color = Color3b::denormalize(Vec3::lerp(
            Color3b::new(201, 68, 56).normalized(),
            Color3b::new(205, 130, 56).normalized(),
            (self.sun_azimuty_rotate_gradient.get(self.time).abs() / 22.5).clamp(0.0, 1.0)
        ));
    }

    pub fn draw(&mut self, global_renderer: &mut GlobalRenderer) {
        // draw sky dome
        let (dome_mesh, dome_material) = self.renderer.as_mut().unwrap();
        global_renderer.draw(&dome_mesh, &mut dome_material.borrow_mut());


        self.sky_bodies.draw(global_renderer);

        // sun azimuty
        let azimuty_alpha = self.sun_azimuty_alpha_gradient.get(self.time);

        if azimuty_alpha > 0.0 {
            let mut sun_azimuty_matrix = Matrix4::IDENTITY;
            sun_azimuty_matrix.rotate_z(self.sun_azimuty_rotate_gradient.get(self.time));

            global_renderer.set_push_constant(0, &sun_azimuty_matrix);
            global_renderer.set_push_constant(Matrix4::SIZEOF, &azimuty_alpha);
            global_renderer.draw(&dome_mesh, &mut self.sun_azimuty_material.as_mut().unwrap().borrow_mut());
        }


        self.clouds.draw(global_renderer);
    }

    pub fn set_fog_distance(&mut self, distance: f32) {
        self.fog_distance = distance;
        self.fog_norm_distance = 1.0 / Chunk::CHUNK_SIZEF.x / distance;
    }

    pub fn set_fog_density(&mut self, density: f32) {
        self.fog_density = density;
    }

    pub fn set_fog(&mut self, value: bool) {
        self.fog_enabled = value as i32;
    }

    pub fn set_sky_color(&mut self, color: Color3b) {
        self.sky_color = color;
    }

    pub fn set_fog_color(&mut self, color: Color3b) {
        self.fog_color = color;
    }
}
