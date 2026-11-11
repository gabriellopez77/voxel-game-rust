use crate::math::{Color3b, KeyFrame};


pub struct DayCycle {
    pub light_color: Color3b,
    pub darkness_color: Color3b,
    pub ambient_color: Color3b,

    cycle_tick: u32,

    ambient_color_gradient: KeyFrame<Color3b>,
}

impl DayCycle {
    pub const FULL_CYCLE_TICKS: u32 = 24000;

    pub fn new() -> Self {
        Self {
            light_color: Color3b::BLACK,
            darkness_color: Color3b::BLACK,
            ambient_color: Color3b::BLACK,

            cycle_tick: 0,

            ambient_color_gradient: KeyFrame::new(|current, next, factor| Color3b::mix(current, next, factor)),
        }
    }

    pub fn get_tick(&self) -> u32 { self.cycle_tick }

    pub fn start(&mut self) {
        self.ambient_color_gradient.set_frames(vec![
            (0.0, Color3b::hex(0xFFFFFF)),
            (12000.0, Color3b::hex(0xFFFFFF)),
            (14000.0, Color3b::hex(0x2A2A47)),
            (22000.0, Color3b::hex(0x2A2A47)),
            (24000.0, Color3b::hex(0xFFFFFF)),
        ]);

        self.light_color = Color3b::new(255, 255, 255);
        self.darkness_color = Color3b::new(24, 24, 24);
        self.ambient_color = Color3b::new(255, 0, 0);
    }

    pub fn tick(&mut self) {
        self.cycle_tick += 1;

        if self.cycle_tick > Self::FULL_CYCLE_TICKS { self.cycle_tick = 0 }


        self.ambient_color_gradient.update(self.cycle_tick as f32);
        self.ambient_color = self.ambient_color_gradient.get_value();
    }
}
