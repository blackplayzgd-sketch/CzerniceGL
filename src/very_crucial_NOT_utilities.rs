use rand::random;
use crate::renderer::data::GpuPuttable;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Point {x, y, vx: 0.0, vy: 0.0}
    }

    pub fn random() -> Self {
        Point {
            x: random::<f32>(),
            y: random::<f32>(),
            vx: 0.0,
            vy: 0.0
        }
    }

    pub fn update(&mut self) {
        self.x += self.vx;
        self.y += self.vy
    }
}

impl GpuPuttable for Point {
    fn stride() -> usize {
        4 * 4
    }
}