use crate::math::{Matrix4, Transform, Vec3};


#[derive(Default)]
pub struct InterporlatedTransform {
    current: Transform,
    previous: Transform,
}

impl InterporlatedTransform {
    pub fn new() -> Self {
        Self {
            current: Transform::new(),
            previous: Transform::new(),
        }
    }

    pub fn from(position: Vec3, rotation: Vec3, scale: Vec3) -> Self {
        Self {
            current: Transform::from(position, rotation, scale),
            previous: Transform::new(),
        }
    }

    pub fn get_position(&self) -> Vec3 { self.current.position }
    pub fn get_rotation(&self) -> Vec3 { self.current.rotation }
    pub fn get_scale(&self) -> Vec3 { self.current.scale }

    pub fn get_transform(&self, tick_alpha: f32) -> Transform {
        let position = Vec3::lerp(self.previous.position, self.current.position, tick_alpha);
        let rotation = Vec3::lerp(self.previous.rotation, self.current.rotation, tick_alpha);
        let scale = Vec3::lerp(self.previous.scale, self.current.scale, tick_alpha);

        return Transform { position, rotation, scale };
    }

    pub fn new_frame(&mut self) { self.previous = self.current }

    pub fn set_position(&mut self, position: Vec3) { self.current.position = position }
    pub fn set_rotation(&mut self, rotation: Vec3) { self.current.rotation = rotation }
    pub fn set_scale(&mut self, scale: Vec3) { self.current.scale = scale }

    pub fn add_position(&mut self, position: Vec3) { self.current.position += position }
    pub fn add_rotation(&mut self, rotation: Vec3) { self.current.rotation += rotation }
    pub fn add_scale(&mut self, scale: Vec3) { self.current.scale += scale }

    pub fn set_from_transform(&mut self, transform: Transform) { self.current = transform }

    pub fn set_from_matrix(&mut self, matrix: &Matrix4) {
        self.set_position(matrix.get_translate());
        self.set_rotation(matrix.get_rotation_euler());
        self.set_scale(matrix.get_scale());
    }
}
