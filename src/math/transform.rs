use crate::math::{Matrix4, Vec3};


#[derive(Clone, Copy, Default)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Transform {
    pub fn new() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ZERO,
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
