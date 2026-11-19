use std::ops::Mul;

use crate::math::Vec3;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Color3b {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color3b {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255 };

    pub fn rand() -> Self {
        Self::new(
            fastrand::u8(0..=255),
            fastrand::u8(0..=255),
            fastrand::u8(0..=255)
        )
    }

    pub const fn new(r: u8, g: u8, b: u8) -> Self { Self { r, g, b } }
    pub const fn from1(value: u8) -> Self { Self { r: value, g: value, b: value } }

    pub const fn hex(hex: u32) -> Self {
        let r = (hex >> 16) as u8;
        let g = (hex >> 8) as u8;
        let b = (hex >> 0) as u8;

        return Self { r, g, b };
    }

    pub const fn denormalize(color: Vec3) -> Self {
        Self::new(
            (color.x * 255.0) as u8,
            (color.y * 255.0) as u8,
            (color.z * 255.0) as u8,
        )
    }

    pub const fn mix(a: Self, b: Self, factor: f32) -> Self {
        let r = a.r as f32 + (b.r as f32 - a.r as f32) * factor;
        let g = a.g as f32 + (b.g as f32 - a.g as f32) * factor;
        let b = a.b as f32 + (b.b as f32 - a.b as f32) * factor;

        return Color3b::new(r as u8, g as u8, b as u8);
    }

    pub fn normalized(self) -> Vec3 {
        Vec3::new(self.r as f32, self.g as f32, self.b as f32) / 255.0
    }
}


impl Mul for Color3b {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        let result = self.normalized() * other.normalized();

        return Self::new(
            (result.x * 255.0) as u8,
            (result.y * 255.0) as u8,
            (result.z * 255.0) as u8,
        );
    }
}
