use crate::math::Quaternion;
use crate::render::ShaderTypeAlignment;

use super::Vec4;
use super::Vec3;
use std::f32;
use std::ops::Mul;


#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Matrix4 {
    pub m: [Vec4; 4]
}

impl Matrix4 {
    pub const SIZEOF: usize = size_of::<Self>();

    pub const ZERO: Matrix4 = Self { m: [Vec4::ZERO; 4] };
    pub const IDENTITY: Matrix4 = Self {
        m: [
            Vec4{ x: 1.0, y: 0.0, z: 0.0, w: 0.0 },
            Vec4{ x: 0.0, y: 1.0, z: 0.0, w: 0.0 },
            Vec4{ x: 0.0, y: 0.0, z: 1.0, w: 0.0 },
            Vec4{ x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
        ]
    };

    pub fn from(v1: Vec4, v2: Vec4, v3: Vec4, v4: Vec4) -> Self {
        Self { m: [v1, v2, v3, v4] }
    }


    pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32) -> Self {
        let mut result = Matrix4::IDENTITY;

        result.m[0].x = 2.0 / (right - left);
        result.m[1].y = 2.0 / (top - bottom);
        result.m[2].z = -1.0;
        result.m[3].x = -(right + left) / (right - left);
        result.m[3].y = -(top + bottom) / (top - bottom);

        return result;
    }

    pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Self {
        let tan_half_fov = (fov.to_radians() / 2.0).tan();

        let mut result = Matrix4::ZERO;

        result.m[0].x = 1.0 / (aspect * tan_half_fov);
        result.m[1].y = 1.0 / tan_half_fov;
        result.m[2].z = - (far + near) / (far - near);
        result.m[2].w = - 1.0;
        result.m[3].z = - (2.0 * far * near) / (far - near);

        return result;
    }

    pub fn look_at(eye: Vec3, target: Vec3) -> Self {
        let f = (target - eye).normalized();
        let s = f.cross(Vec3::UP).normalized();
        let u = s.cross(f);

        let mut result = Matrix4::IDENTITY;

        result.m[0].x =  s.x;
        result.m[1].x =  s.y;
        result.m[2].x =  s.z;
        result.m[0].y =  u.x;
        result.m[1].y =  u.y;
        result.m[2].y =  u.z;
        result.m[0].z = -f.x;
        result.m[1].z = -f.y;
        result.m[2].z = -f.z;
        result.m[3].x = -s.dot(eye);
        result.m[3].y = -u.dot(eye);
        result.m[3].z =  f.dot(eye);

        return result;
    }

    pub fn get_row0(&self) -> Vec4 { Vec4::new(self.m[0].x, self.m[1].x, self.m[2].x, self.m[3].x) }
    pub fn get_row1(&self) -> Vec4 { Vec4::new(self.m[0].y, self.m[1].y, self.m[2].y, self.m[3].y) }
    pub fn get_row2(&self) -> Vec4 { Vec4::new(self.m[0].z, self.m[1].z, self.m[2].z, self.m[3].z) }
    pub fn get_row3(&self) -> Vec4 { Vec4::new(self.m[0].w, self.m[1].w, self.m[2].w, self.m[3].w) }

    /// AI CODE
    pub fn get_translate(&self) -> Vec3 {
        Vec3::new(
            self.m[3].x,
            self.m[3].y,
            self.m[3].z
        )
    }

    /// AI CODE
    pub fn get_scale(&self) -> Vec3 {
        Vec3::new(
            (self.m[0].x.powf(2.0) + self.m[0].y.powf(2.0) + self.m[0].z.powf(2.0)).sqrt(),
            (self.m[1].x.powf(2.0) + self.m[1].y.powf(2.0) + self.m[1].z.powf(2.0)).sqrt(),
            (self.m[2].x.powf(2.0) + self.m[2].y.powf(2.0) + self.m[2].z.powf(2.0)).sqrt(),
        )
    }


    /// AI CODE
    pub fn get_rotation(&self) -> Quaternion {
        // Step 1: Remove a escala das colunas (usando o seu método get_scale)
        let scale = self.get_scale();

        let sx = if scale.x == 0.0 { 1.0 } else { scale.x };
        let sy = if scale.y == 0.0 { 1.0 } else { scale.y };
        let sz = if scale.z == 0.0 { 1.0 } else { scale.z };

        // Mapeia a matriz de rotação 3x3 pura (m[coluna].linha)
        let r00 = self.m[0].x / sx;
        let r10 = self.m[1].x / sy;
        let r20 = self.m[2].x / sz;

        let r01 = self.m[0].y / sx;
        let r11 = self.m[1].y / sy;
        let r21 = self.m[2].y / sz;

        let r02 = self.m[0].z / sx;
        let r12 = self.m[1].z / sy;
        let r22 = self.m[2].z / sz;

        // Step 2: Calcula o traço da matriz
        let trace = r00 + r11 + r22;

        let mut q = Quaternion::IDENTITY;

        if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0; // s = 4 * q.w
            q.w = 0.25 * s;
            q.x = (r12 - r21) / s;
            q.y = (r20 - r02) / s;
            q.z = (r01 - r10) / s;
        }
        else if (r00 > r11) && (r00 > r22) {
            let s = (1.0 + r00 - r11 - r22).sqrt() * 2.0; // s = 4 * q.x
            q.w = (r12 - r21) / s;
            q.x = 0.25 * s;
            q.y = (r01 + r10) / s;
            q.z = (r20 + r02) / s;
        }
        else if r11 > r22 {
            let s = (1.0 + r11 - r00 - r22).sqrt() * 2.0; // s = 4 * q.y
            q.w = (r20 - r02) / s;
            q.x = (r01 + r10) / s;
            q.y = 0.25 * s;
            q.z = (r12 + r21) / s;
        }
        else {
            let s = (1.0 + r22 - r00 - r11).sqrt() * 2.0; // s = 4 * q.z
            q.w = (r01 - r10) / s;
            q.x = (r20 + r02) / s;
            q.y = (r12 + r21) / s;
            q.z = 0.25 * s;
        }

        // Retorna o quaternion normalizado para garantir estabilidade numérica
        let len = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
        if len > 0.0 {
            q.x /= len;
            q.y /= len;
            q.z /= len;
            q.w /= len;
        }

        return q;
    }

    /// AI CODE
    pub fn get_rotation_euler(&self) -> Vec3 {
        let scale = self.get_scale();

        // Evita divisão por zero caso a escala seja nula
        let sx = if scale.x == 0.0 { 1.0 } else { scale.x };
        let sy = if scale.y == 0.0 { 1.0 } else { scale.y };
        let sz = if scale.z == 0.0 { 1.0 } else { scale.z };

        // Extrai os elementos da rotação normalizados (removendo a escala)
        // m[coluna].linha
        let r00 = self.m[0].x / sx; // Coluna 0, Linha 0
        let r10 = self.m[1].x / sy; // Coluna 1, Linha 0
        let r20 = self.m[2].x / sz; // Coluna 2, Linha 0
        let r21 = self.m[2].y / sz; // Coluna 2, Linha 1
        let r22 = self.m[2].z / sz; // Coluna 2, Linha 2

        let pitch: f32;
        let yaw: f32;
        let roll: f32;

        // Tratamento de Gimbal Lock baseado na ordem de multiplicação X * Y * Z
        if r20 < 1.0 {
            if r20 > -1.0 {
                yaw = r20.asin();
                pitch = f32::atan2(-r21, r22);
                roll = f32::atan2(-r10, r00);
            } else {
                // r20 == -1.0
                yaw = -f32::consts::PI / 2.0;
                pitch = 0.0;
                roll = f32::atan2(self.m[0].y, self.m[1].y);
            }
        } else {
            // r20 == 1.0
            yaw = f32::consts::PI / 2.0;
            pitch = 0.0;
            roll = f32::atan2(self.m[0].y, self.m[1].y);
        }

        Vec3::new(pitch.to_degrees(), yaw.to_degrees(), roll.to_degrees())
    }

    pub fn remove_translation(&self) -> Self {
        Self {
            m: [self.m[0], self.m[1], self.m[2], Vec4{x: 0.0, y: 0.0, z: 0.0, w: 1.0}],
        }
    }


    pub fn translatev(&mut self, value: Vec3) { self.translate(value.x, value.y, value.z); }
    pub fn scalev(&mut self, value: Vec3) { self.scale(value.x, value.y, value.z); }
    pub fn rotatev(&mut self, angle: f32, value: Vec3) { self.rotate(angle, value.x, value.y, value.z); }

    pub fn rotate_x(&mut self, angle: f32) { self.rotate(angle, 1.0, 0.0, 0.0); }
    pub fn rotate_y(&mut self, angle: f32) { self.rotate(angle, 0.0, 1.0, 0.0); }
    pub fn rotate_z(&mut self, angle: f32) { self.rotate(angle, 0.0, 0.0, 1.0); }

    pub fn rotate_quaternion(&mut self, quat: Quaternion) {
        *self = *self * quat.to_mat4();
    }

    pub fn rotatev_xyz(&mut self, rotation: Vec3) {
        self.rotate(rotation.x, 1.0, 0.0, 0.0);
        self.rotate(rotation.y, 0.0, 1.0, 0.0);
        self.rotate(rotation.z, 0.0, 0.0, 1.0);
    }

    pub fn rotate_xyz(&mut self, x: f32, y: f32, z: f32) {
        self.rotate(x, 1.0, 0.0, 0.0);
        self.rotate(y, 0.0, 1.0, 0.0);
        self.rotate(z, 0.0, 0.0, 1.0);
    }

    pub fn translate(&mut self, x: f32, y: f32, z: f32) {
        self.m[3] = self.m[0] * x +
                    self.m[1] * y +
                    self.m[2] * z +
                    self.m[3];
    }

    pub fn scale(&mut self, x: f32, y: f32, z: f32) {
        let mut result = Matrix4::ZERO;

        result.m[0] = self.m[0] * x;
        result.m[1] = self.m[1] * y;
        result.m[2] = self.m[2] * z;
        result.m[3] = self.m[3];

        *self = result;
    }

    pub fn rotate(&mut self, angle: f32, dx: f32, dy: f32, dz: f32) {
        // rotation is redudant
        if angle == 0.0 { return }

        let a = angle.to_radians();
        let c = a.cos();
        let s = a.sin();

        let axis = Vec3::new(dx, dy, dz).normalized();
        let temp = axis * (1.0 - c);

        let mut rot = Matrix4::ZERO;

        rot.m[0].x = c + temp.x * axis.x;
        rot.m[0].y = temp.x * axis.y + s * axis.z;
        rot.m[0].z = temp.x * axis.z - s * axis.y;

        rot.m[1].x = temp.y * axis.x - s * axis.z;
        rot.m[1].y = c + temp.y * axis.y;
        rot.m[1].z = temp.y * axis.z + s * axis.x;

        rot.m[2].x = temp.z * axis.x + s * axis.y;
        rot.m[2].y = temp.z * axis.y - s * axis.x;
        rot.m[2].z = c + temp.z * axis.z;

        let mut result = Matrix4::ZERO;

        result.m[0] = self.m[0] * rot.m[0].x + self.m[1] * rot.m[0].y + self.m[2] * rot.m[0].z;
        result.m[1] = self.m[0] * rot.m[1].x + self.m[1] * rot.m[1].y + self.m[2] * rot.m[1].z;
        result.m[2] = self.m[0] * rot.m[2].x + self.m[1] * rot.m[2].y + self.m[2] * rot.m[2].z;
        result.m[3] = self.m[3];

        *self = result;
    }
}

impl ShaderTypeAlignment for Matrix4 { const ALIGNMENT: usize = 64; }

impl Mul for Matrix4 {
    type Output = Self;

    fn mul(self, other: Matrix4) -> Self {
        let src_a0 = self.m[0];
        let src_a1 = self.m[1];
        let src_a2 = self.m[2];
        let src_a3 = self.m[3];

        let src_b0 = &other.m[0];
        let src_b1 = &other.m[1];
        let src_b2 = &other.m[2];
        let src_b3 = &other.m[3];

        return Matrix4::from(
            src_a3 * src_b0.w + src_a2 * src_b0.z + src_a1 * src_b0.y + src_a0 * src_b0.x,
            src_a3 * src_b1.w + src_a2 * src_b1.z + src_a1 * src_b1.y + src_a0 * src_b1.x,
            src_a3 * src_b2.w + src_a2 * src_b2.z + src_a1 * src_b2.y + src_a0 * src_b2.x,
            src_a3 * src_b3.w + src_a2 * src_b3.z + src_a1 * src_b3.y + src_a0 * src_b3.x
        );
    }
}

impl Mul<Vec4> for Matrix4 {
    type Output = Vec4;

    fn mul(self, v: Vec4) -> Vec4 {
        let mul0 = self.m[0] * v.x;
        let mul1 = self.m[1] * v.y;
        let add0 = mul0 + mul1;
        let mul2 = self.m[2] * v.z;
        let mul3 = self.m[3] * v.w;
        let add1 = mul2 + mul3;
        let add2 = add0 + add1;

        return add2;
    }
}

impl Mul<f32> for Matrix4 {
    type Output = Self;

    fn mul(self, v: f32) -> Self {
        Matrix4::from(
            self.m[0] * v,
            self.m[1] * v,
            self.m[2] * v,
            self.m[3] * v
        )
    }
}
