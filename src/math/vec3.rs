use std::ops::{Add, Mul, Div, Sub, AddAssign, MulAssign, DivAssign, SubAssign, Neg};

use crate::{math::{Vec2, Vec3i, Vec4, math}, render::ShaderTypeAlignment};


#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const UP: Vec3 = Vec3{ x: 0.0, y: 1.0, z: 0.0 };

    pub const fn new(x: f32, y: f32, z: f32 ) -> Self { Self { x, y, z, } }
    pub const fn from1(value: f32) -> Self { Self { x: value, y: value, z: value } }
    pub const fn from4(v: Vec4) -> Self { Self { x: v.x, y: v.y, z: v.z } }

    pub fn random_dir() -> Self {
        Self::new(
            math::rand_range_f32(-1.0, 1.0),
            math::rand_range_f32(0.1, 1.0),
            math::rand_range_f32(-1.0, 1.0),
        )
    }

    pub const fn lerp(a: Self, b: Self, t: f32) -> Self {
        Vec3::new(
            math::lerp(a.x, b.x, t),
            math::lerp(a.y, b.y, t),
            math::lerp(a.z, b.z, t),
        )
    }

    pub fn dir_from_rotation(rotation: Vec2) -> Self {
        Self::new(
            f32::to_radians(rotation.x).cos() * f32::to_radians(rotation.y).cos(),
            f32::to_radians(rotation.y).sin(),
            f32::to_radians(rotation.x).sin() * f32::to_radians(rotation.y).cos()
        )
    }


    pub const fn as_vec3i(self) -> Vec3i { Vec3i::new(self.x as i32, self.y as i32, self.z as i32) }

    pub const fn from_arr(arr: [f32; 3]) -> Self { Self::new(arr[0], arr[1], arr[2]) }

    pub fn dot(self, other: Self) -> f32 {
        let temp = self * other;

        temp.x + temp.y + temp.z
    }

    pub fn normalized(self) -> Self {
        self * 1.0 / self.dot(self).sqrt()
    }

    pub fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x
        }
    }

    pub fn length(self) -> f32 { ((self.x * self.x) + (self.y * self.y) + (self.z * self.z)).sqrt() }
}

impl ShaderTypeAlignment for Vec3 { const ALIGNMENT: usize = 16; }

impl Add for Vec3 { type Output = Self; fn add(self, o: Self) -> Self { Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Mul for Vec3 { type Output = Self; fn mul(self, o: Self) -> Self { Vec3::new(self.x * o.x, self.y * o.y, self.z * o.z) } }
impl Div for Vec3 { type Output = Self; fn div(self, o: Self) -> Self { Vec3::new(self.x / o.x, self.y / o.y, self.z / o.z) } }
impl Sub for Vec3 { type Output = Self; fn sub(self, o: Self) -> Self { Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Add<f32> for Vec3 { type Output = Self; fn add(self, o: f32) -> Self { Vec3::new(self.x + o, self.y + o, self.z + o) } }
impl Mul<f32> for Vec3 { type Output = Self; fn mul(self, o: f32) -> Self { Vec3::new(self.x * o, self.y * o, self.z * o) } }
impl Div<f32> for Vec3 { type Output = Self; fn div(self, o: f32) -> Self { Vec3::new(self.x / o, self.y / o, self.z / o) } }
impl Sub<f32> for Vec3 { type Output = Self; fn sub(self, o: f32) -> Self { Vec3::new(self.x - o, self.y - o, self.z - o) } }

impl AddAssign for Vec3 { fn add_assign(&mut self, o: Self) { self.x += o.x; self.y += o.y; self.z += o.z; } }
impl MulAssign for Vec3 { fn mul_assign(&mut self, o: Self) { self.x *= o.x; self.y *= o.y; self.z *= o.z; } }
impl DivAssign for Vec3 { fn div_assign(&mut self, o: Self) { self.x /= o.x; self.y /= o.y; self.z /= o.z; } }
impl SubAssign for Vec3 { fn sub_assign(&mut self, o: Self) { self.x -= o.x; self.y -= o.y; self.z -= o.z; } }
impl AddAssign<f32> for Vec3 { fn add_assign(&mut self, o: f32) { self.x += o; self.y += o; self.z += o; } }
impl MulAssign<f32> for Vec3 { fn mul_assign(&mut self, o: f32) { self.x *= o; self.y *= o; self.z *= o; } }
impl DivAssign<f32> for Vec3 { fn div_assign(&mut self, o: f32) { self.x /= o; self.y /= o; self.z /= o; } }
impl SubAssign<f32> for Vec3 { fn sub_assign(&mut self, o: f32) { self.x -= o; self.y -= o; self.z -= o; } }

impl Neg for Vec3 { type Output = Self; fn neg(self) -> Vec3 { Vec3::new(-self.x, -self.y, -self.z) } }

impl Div<Vec3> for f32 { type Output = Vec3; fn div(self, o: Vec3) -> Vec3 { Vec3::new(self / o.x, self / o.y, self / o.z) }  }
