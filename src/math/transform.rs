use crate::math::{Matrix4, Vec3};


#[derive(Clone, Copy, Default)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Transform {
    pub const fn new() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ZERO,
        }
    }

    pub const fn from(position: Vec3, rotation: Vec3, scale: Vec3) -> Self {
        Self {
            position,
            rotation,
            scale
        }
    }

    pub fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        Self {
            position: Vec3::lerp(a.position, b.position, t),
            rotation: Vec3::lerp(a.rotation, b.rotation, t),
            scale: Vec3::lerp(a.scale, b.scale, t),
        }
    }

    pub fn to_matrix(&self) -> Matrix4 {
        let mut matrix = Matrix4::IDENTITY;

        matrix.translatev(self.position);
        matrix.rotatev_xyz(self.rotation);
        matrix.scalev(self.scale);

        return matrix;
    }

    pub fn to_matrix_origin_center(&self) -> Matrix4 { self.to_matrix_origin(self.scale * 0.5) }

    pub fn to_matrix_origin(&self, origin: Vec3) -> Matrix4 {
        let mut matrix = Matrix4::IDENTITY;

        matrix.translatev(self.position);

        matrix.translatev(origin);
        matrix.rotatev_xyz(self.rotation);
        matrix.translatev(-origin);

        matrix.scalev(self.scale);

        return matrix;
    }
}
