use std::ops::{Add, Mul, Div, Sub, AddAssign, MulAssign, DivAssign, SubAssign, Neg};


#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self { Self { x, y, } }
    pub const fn from1(value: f32) -> Self { Self { x: value, y: value } }

    pub fn length(self) -> f32 { ((self.x * self.x) + (self.y * self.y)).sqrt() }

    pub fn dot(self, other: Self) -> f32 {
        let temp = self * other;

        temp.x + temp.y
    }
}


impl Add for Vec2 { type Output = Self; fn add(self, o: Self) -> Self { Self { x: self.x + o.x, y: self.y + o.y, } } }
impl Mul for Vec2 { type Output = Self; fn mul(self, o: Self) -> Self { Self { x: self.x * o.x, y: self.y * o.y, } } }
impl Div for Vec2 { type Output = Self; fn div(self, o: Self) -> Self { Self { x: self.x / o.x, y: self.y / o.y, } } }
impl Sub for Vec2 { type Output = Self; fn sub(self, o: Self) -> Self { Self { x: self.x - o.x, y: self.y - o.y, } } }
impl Add<f32> for Vec2 { type Output = Self; fn add(self, o: f32) -> Self { Self { x: self.x + o, y: self.y + o, } } }
impl Mul<f32> for Vec2 { type Output = Self; fn mul(self, o: f32) -> Self { Self { x: self.x * o, y: self.y * o, } } }
impl Div<f32> for Vec2 { type Output = Self; fn div(self, o: f32) -> Self { Self { x: self.x / o, y: self.y / o, } } }
impl Sub<f32> for Vec2 { type Output = Self; fn sub(self, o: f32) -> Self { Self { x: self.x - o, y: self.y - o, } } }

impl AddAssign for Vec2 { fn add_assign(&mut self, o: Self) { self.x += o.x; self.y += o.y; } }
impl MulAssign for Vec2 { fn mul_assign(&mut self, o: Self) { self.x *= o.x; self.y *= o.y; } }
impl DivAssign for Vec2 { fn div_assign(&mut self, o: Self) { self.x /= o.x; self.y /= o.y; } }
impl SubAssign for Vec2 { fn sub_assign(&mut self, o: Self) { self.x -= o.x; self.y -= o.y; } }
impl AddAssign<f32> for Vec2 { fn add_assign(&mut self, o: f32) { self.x += o; self.y += o; } }
impl MulAssign<f32> for Vec2 { fn mul_assign(&mut self, o: f32) { self.x *= o; self.y *= o; } }
impl DivAssign<f32> for Vec2 { fn div_assign(&mut self, o: f32) { self.x /= o; self.y /= o; } }
impl SubAssign<f32> for Vec2 { fn sub_assign(&mut self, o: f32) { self.x -= o; self.y -= o; } }
impl Neg for Vec2 { type Output = Self; fn neg(self) -> Vec2 { Vec2::new(-self.x, -self.y) } }
