use std::f32;

use crate::math::{KeyFrame, Transform, Vec3};


#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnimationRunMode {
    Repeat,
    Once,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnimationStatus {
    Finished,
    Running,
}

pub struct AnimationFrame {
    position_frames: KeyFrame<Vec3>,
    scale_frames: KeyFrame<Vec3>,
    rotation_frames: KeyFrame<Vec3>,

    run_mode: AnimationRunMode,

    pub speed: u32,

    highest_key: u32,
    time: u32,
    run: bool,
}

impl AnimationFrame {
    pub fn new(run_mode: AnimationRunMode) -> Self {
        Self {
            position_frames: KeyFrame::new(|a, b, factor| Vec3::lerp(a, b, factor)),
            scale_frames: KeyFrame::new(|a, b, factor| Vec3::lerp(a, b, factor)),
            rotation_frames: KeyFrame::new(|a, b, factor| Vec3::lerp(a, b, factor)),

            run_mode,

            speed: 1,

            highest_key: 0,
            time: 0,
            run: false,
        }
    }

    pub fn is_running(&self) -> bool { self.run }

    pub fn start(&mut self, speed: u32, frames: Vec<(u32, Option<Vec3>, Option<Vec3>, Option<Vec3>)>) {
        let mut positions = Vec::<(f32, Vec3)>::new();
        let mut scales = Vec::<(f32, Vec3)>::new();
        let mut rotations = Vec::<(f32, Vec3)>::new();

        let mut highest_key = u32::MIN;

        for (key, position, scale, rotation) in &frames {
            highest_key = highest_key.max(*key);

            if let Some(position) = position {
                positions.push((*key as f32, *position));
            }

            if let Some(scale) = scale {
                scales.push((*key as f32, *scale));
            }

            if let Some(rotation) = rotation {
                rotations.push((*key as f32, *rotation));
            }
        }

        self.speed = speed;
        self.highest_key = highest_key;

        self.position_frames.set_frames(positions);
        self.scale_frames.set_frames(scales);
        self.rotation_frames.set_frames(rotations);
    }

    pub fn play(&mut self) {
        if !self.run {
            self.time = 0;
            self.run = true;
        }
    }

    pub fn reset(&mut self) {
        self.time = 0;
        self.run = false;
    }

    pub fn update(&mut self) -> Option<(Transform, AnimationStatus)> {
        if !self.run && self.run_mode != AnimationRunMode::Repeat {
            return None;
        }

        self.time += self.speed;

        let mut finished = false;

        if self.time >= self.highest_key {
            self.run = false;
            finished = true;

            if self.run_mode == AnimationRunMode::Repeat {
                self.time = 0;
                self.run = true;
            }
        }

        self.position_frames.update(self.time as f32);
        self.scale_frames.update(self.time as f32);
        self.rotation_frames.update(self.time as f32);

        let key_frame = Transform {
            position: self.position_frames.get_value(),
            scale: self.scale_frames.get_value(),
            rotation: self.rotation_frames.get_value()
        };

        return Some((key_frame, if finished { AnimationStatus::Finished } else { AnimationStatus::Running }));
    }
}
