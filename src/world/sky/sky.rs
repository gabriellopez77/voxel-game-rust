use std::{cell::RefCell, rc::Rc};

use crate::{
    math::{self, Color3b, KeyFrame, Matrix4},
    render::{GlobalRenderer, Material, Mesh, core::raw_buffer::BufferFlags},
    resources::ResourcesManager,
    world::{
        Chunk,
        player::Camera,
        sky::{Clouds, SkyBodies}
    }
};

pub struct Sky {
    dome_renderer: Option<(Mesh, Rc<RefCell<Material>>)>,
    sun_azimuty_material: Option<Rc<RefCell<Material>>>,

    clouds: Clouds,
    sky_bodies: SkyBodies,

    fog_enabled: bool,
    fog_distance: f32,
    fog_density: f32,
    fog_color: Color3b,
    sky_color: Color3b,


    sky_color_gradient: KeyFrame<Color3b>,
    fog_color_gradient: KeyFrame<Color3b>,

    sun_azimuty_color: Color3b,
    sun_azimuty_transparency: f32,
    sun_azimuty_rotate_gradient: KeyFrame<f32>,
}


impl Sky {
    pub fn new() -> Self {
        Self {
            dome_renderer: None,
            sun_azimuty_material: None,

            clouds: Clouds::new(),
            sky_bodies: SkyBodies::new(),

            fog_enabled: true,
            fog_distance: 0.0,
            fog_density: 0.0,
            fog_color: Color3b::BLACK,
            sky_color: Color3b::BLACK,

            sky_color_gradient: KeyFrame::new(|current, next, factor| Color3b::mix(current, next, factor)),
            fog_color_gradient: KeyFrame::new(|current, next, factor| Color3b::mix(current, next, factor)),

            sun_azimuty_color: Color3b::new(201, 68, 56),
            sun_azimuty_transparency: 0.0,
            sun_azimuty_rotate_gradient: KeyFrame::new(|current, next, factor| math::lerp(current, next, factor)),
        }
    }

    pub fn start(&mut self, resources_manager: &ResourcesManager, global_renderer: &mut GlobalRenderer) {
        let (vertices, indices) = ResourcesManager::gen_sphere(16.0, 16.0);

        let (mut mesh, material) = global_renderer.create_mesh_and_get_material("sky/dome");
        mesh.set(&vertices, &indices, BufferFlags::VRAM | BufferFlags::ONCE);

        self.dome_renderer = Some((mesh, material));
        self.sun_azimuty_material = Some(global_renderer.get_material("sky/sunAzimuty"));


        self.sky_bodies.start(resources_manager, global_renderer);
        self.clouds.start(resources_manager, global_renderer);

        self.sky_color_gradient.set_frames(vec![
            (00000.0, Color3b::hex(0x4396FF)),
            (12000.0, Color3b::hex(0x4396FF)),
            (14000.0, Color3b::hex(0x020203)),
            (22000.0, Color3b::hex(0x020203)),
            (24000.0, Color3b::hex(0x4396FF)),
        ]);

        self.fog_color_gradient.set_frames(vec![
            (00000.0, Color3b::hex(0xA7D1FF)),
            (12000.0, Color3b::hex(0xA7D1FF)),
            (13000.0, Color3b::hex(0x415066)),
            (14000.0, Color3b::hex(0x010E22)),
            (22000.0, Color3b::hex(0x010E22)),
            (23500.0, Color3b::hex(0xD9CCC3)),
            (24000.0, Color3b::hex(0xA7D1FF)),
        ]);

        self.sun_azimuty_rotate_gradient.set_frames(vec![
            (00000.0,  11.25),
            (00500.0,  0.0),
            (12000.0,  0.0),
            (13000.0, -22.5),
            (14000.0,  0.0),
            (22000.0,  0.0),
            (23000.0,  22.5),
            (24000.0,  11.25),
        ]);

        self.set_sky_color(self.sky_color_gradient.get_start_value());
        self.set_fog_color(self.fog_color_gradient.get_start_value());
    }

    pub fn tick(&mut self, cycle_tick: u32, camera: &Camera, render_distance: i32) {
        self.sun_azimuty_rotate_gradient.update(cycle_tick as f32);

        self.sky_bodies.tick(cycle_tick);
        self.clouds.tick(camera.get_pos(), cycle_tick);

        if camera.is_underwater {
            let underwater_fog_distance = 0.5;
            let underwater_fog_density = 1.0;
            let underwater_color = Color3b::new(24, 106, 178);

            self.set_sky_color(underwater_color);
            self.set_fog_color(underwater_color);
            self.set_fog_distance(underwater_fog_distance);
            self.set_fog_density(underwater_fog_density);
        }
        else {
            self.sky_color_gradient.update(cycle_tick as f32);
            self.fog_color_gradient.update(cycle_tick as f32);

            self.set_fog_color(self.fog_color_gradient.get_value());
            self.set_sky_color(self.sky_color_gradient.get_value());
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

        let azimuty_rotate_factor = (self.sun_azimuty_rotate_gradient.get_value().abs() / 22.5).clamp(0.0, 1.0);

        self.sun_azimuty_transparency = azimuty_rotate_factor.min(0.75);

        self.sun_azimuty_color = Color3b::mix(
            Color3b::new(201, 68, 56),
            Color3b::new(205, 130, 56),
            azimuty_rotate_factor
        );
    }

    pub fn draw(&mut self, renderer: &mut GlobalRenderer) {
        // draw sky dome
        let (dome_mesh, dome_material) = self.dome_renderer.as_mut().unwrap();
        renderer.draw(&dome_mesh, &mut dome_material.borrow_mut());

        self.sky_bodies.draw(renderer);

        // sun azimuty
        if self.sun_azimuty_transparency > 0.0 {
            let mut sun_azimuty_matrix = Matrix4::IDENTITY;
            sun_azimuty_matrix.rotate_z(self.sun_azimuty_rotate_gradient.get_value());

            renderer.set_push_constant(0, &sun_azimuty_matrix);
            renderer.set_push_constant(Matrix4::SIZEOF, &self.sun_azimuty_transparency);
            renderer.draw(&dome_mesh, &mut self.sun_azimuty_material.as_mut().unwrap().borrow_mut());
        }

        self.clouds.draw(renderer);


        renderer.global_ubo.data.sun_azimuty_color.0 = self.sun_azimuty_color.normalized();
        renderer.global_ubo.data.sky_color.0 = self.sky_color.normalized();

        renderer.global_ubo.data.clouds_color.0 = self.clouds.color.normalized();
        renderer.global_ubo.data.clouds_distance = self.clouds.distance;
        renderer.global_ubo.data.clouds_fog_density = self.clouds.fog_density;

        renderer.global_ubo.data.fog_color.0 = self.fog_color.normalized();
        renderer.global_ubo.data.fog_distance = 1.0 / Chunk::CHUNK_SIZEF.x / self.fog_distance;
        renderer.global_ubo.data.fog_density = self.fog_density;
        renderer.global_ubo.data.fog_enable = self.fog_enabled as u32;
    }

    pub fn set_fog_distance(&mut self, distance: f32) {
        self.fog_distance = distance;
    }

    pub fn set_fog_density(&mut self, density: f32) {
        self.fog_density = density;
    }

    pub fn set_fog(&mut self, value: bool) {
        self.fog_enabled = value;
    }

    pub fn set_sky_color(&mut self, color: Color3b) {
        self.sky_color = color;
    }

    pub fn set_fog_color(&mut self, color: Color3b) {
        self.fog_color = color;
    }
}
