use std::{cell::RefCell, f32};
use std::rc::Rc;

use crate::{
    math::{self, Matrix4, Vec3, Vec4, KeyFrame},
    render::{
        Mesh,
        Material,
        GlobalRenderer,
        vertices_data::{SPRITES_INDICES, CENTER_SPRITES_VERTICES, SkyBodiesVertices},
        core::gpu_buffer::{BufferFlags},
    },
    resources::ResourcesManager,
};


pub struct SkyBodies {
    stars_renderer: Option<(Mesh, Rc<RefCell<Material>>)>,
    sun_moon_renderer: Option<(Mesh, Rc<RefCell<Material>>)>,

    stars_transparency_gradient: KeyFrame<f32>,
    bodies_rotation_gradient: KeyFrame<f32>,

    matrix: Matrix4,
}

impl SkyBodies {
    const RADIUS: f32 = 10.0;
    const STARS_COUNT: usize = 1000;
    const STARS_MAX_DEGREES: f32 = 360.0f32.to_radians();

    pub fn new() -> Self {
        Self {
            stars_renderer: None,
            sun_moon_renderer: None,

            stars_transparency_gradient: KeyFrame::new(|current, next, factor| math::lerp(current, next, factor)),
            bodies_rotation_gradient: KeyFrame::new(|current, next, factor| math::lerp(current, next, factor)),

            matrix: Matrix4::ZERO,
        }
    }

    pub fn start(&mut self, resources: &ResourcesManager, global_renderer: &mut GlobalRenderer) {
        // possible stars colors
        let stars_color = [
            Vec3::new(255.0, 178.0, 085.0) / 255.0,
            Vec3::new(091.0, 157.0, 255.0) / 255.0,
            Vec3::new(173.0, 255.0, 174.0) / 255.0,
            Vec3::new(248.0, 153.0, 255.0) / 255.0,
            Vec3::new(255.0, 255.0, 255.0) / 255.0
        ];

        let texture = &resources.sky_bodies_texture;

        let mut stars_buffer: [SkyBodiesVertices; Self::STARS_COUNT] = [
            SkyBodiesVertices {
                matrix: Matrix4::ZERO,
                uv: Vec4::ZERO,
                color: Vec4::ZERO
            };
            Self::STARS_COUNT
        ];


        // configure stars
        for i in 0..Self::STARS_COUNT {
            let dir = Vec3::new(
               math::rand_range_f32(-Self::STARS_MAX_DEGREES, Self::STARS_MAX_DEGREES),
               math::rand_range_f32(-Self::STARS_MAX_DEGREES, Self::STARS_MAX_DEGREES),
               math::rand_range_f32(-Self::STARS_MAX_DEGREES, Self::STARS_MAX_DEGREES),
            );

            let mut matrix = Matrix4::IDENTITY;
            matrix.translatev(dir.normalized() * Self::RADIUS);
            matrix = matrix * math::look_at_rotation(Vec3::ZERO, dir);
            matrix.scale(0.04, 0.04, 0.04);

            stars_buffer[i] = SkyBodiesVertices {
                matrix,
                uv: Vec4::ZERO,
                color: Vec4::from3(stars_color[fastrand::usize(0..stars_color.len())], 1.0),
            };
        }


        let mut sun_matrix = Matrix4::IDENTITY;
        let sun_pos = Vec3::new(5.0, 0.0, 0.0);
        sun_matrix.translatev(sun_pos);
        sun_matrix.rotate_y(90.0);
        sun_matrix.scale(2.0, 2.0, 2.0);

        let mut moon_matrix = Matrix4::IDENTITY;
        let moon_pos = Vec3::new(-5.0, 0.0, 0.0);
        moon_matrix.translatev(moon_pos);
        moon_matrix.rotate_y(-90.0);
        moon_matrix.scale(2.0, 2.0, 2.0);

        let sun_moon_buffer = [
            SkyBodiesVertices {
                matrix: sun_matrix,
                uv: texture.get_coords("sun").to_uv(),
                color: Vec4::ZERO,
            },

            SkyBodiesVertices {
                matrix: moon_matrix,
                uv: texture.get_coords("moon").to_uv(),
                color: Vec4::ZERO,
            }
        ];

        let (mut stars_mesh, stars_material) = global_renderer.create_mesh_and_get_material("sky/celestialBodies");
        stars_mesh.set(&CENTER_SPRITES_VERTICES, &SPRITES_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);
        stars_mesh.create_instance_buffer_from_arr(&stars_buffer, BufferFlags::VRAM | BufferFlags::ONCE);
        self.stars_renderer = Some((stars_mesh, stars_material));

        let (mut sun_moon_mesh, sun_moon_material) = global_renderer.create_mesh_and_get_material("sky/celestialBodies");
        sun_moon_material.borrow_mut().texture_idx = resources.sky_bodies_texture.get_idx();
        sun_moon_mesh.set(&CENTER_SPRITES_VERTICES, &SPRITES_INDICES, BufferFlags::VRAM | BufferFlags::ONCE);
        sun_moon_mesh.create_instance_buffer_from_arr(&sun_moon_buffer, BufferFlags::VRAM | BufferFlags::ONCE);
        self.sun_moon_renderer = Some((sun_moon_mesh, sun_moon_material));



        self.stars_transparency_gradient.set_frames(vec![
            (0.0, 0.0),
            (12500.0, 0.0),
            (14000.0, 1.0),
            (23000.0, 1.0),
            (23500.0, 0.0),
        ]);

        self.bodies_rotation_gradient.set_frames(vec![
            (0.0,   22.5),
            (6000.0, 90.0),
            (13000.0,  180.0),
            (18000.0,  270.0),
            (24000.0,  382.5),
        ]);
    }

    pub fn tick(&mut self, cycle_tick: u32) {
        self.bodies_rotation_gradient.update(cycle_tick as f32);
        self.stars_transparency_gradient.update(cycle_tick as f32);

        let mut model_matrix = Matrix4::IDENTITY;
        model_matrix.rotate_z(self.bodies_rotation_gradient.get_value());

        self.matrix = model_matrix;
    }

    pub fn draw(&mut self, renderer: &mut GlobalRenderer) {
        let stars_transparency = self.stars_transparency_gradient.get_value();

        if stars_transparency > 0.0 {
            let (mesh, material) = self.stars_renderer.as_mut().unwrap();

            renderer.set_push_constant(&self.matrix);
            renderer.set_push_constant(&stars_transparency);
            renderer.draw_instanced(&mesh, &mut material.borrow_mut(), Self::STARS_COUNT);
        }

        let (mesh, material) = self.sun_moon_renderer.as_mut().unwrap();

        renderer.set_push_constant(&self.matrix);
        renderer.set_push_constant(&stars_transparency);
        renderer.set_push_constant(&material.borrow().texture_idx);
        renderer.draw_instanced(&mesh, &mut material.borrow_mut(), 2);
    }
}
