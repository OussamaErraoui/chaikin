use crate::points::Point;

pub const MAX_ITERATIONS: usize = 7;
pub const STEP_INTERVAL: f32 = 0.5;

pub struct Animator {
    pub steps: Vec<Vec<Point>>,
    pub current_step: usize,
    pub timer: f32,
    pub active: bool,
}

impl Animator {
    pub fn new() -> Self {
        Self {
            steps: Vec::new(),
            current_step: 0,
            timer: 0.0,
            active: false,
        }
    }
}
