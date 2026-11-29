use crate::points::Point;
use crate::algo::generate_steps;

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

    pub fn start(&mut self, points: &[Point]) {
        self.steps = generate_steps(points, MAX_ITERATIONS);
        self.current_step = 0;
        self.timer = 0.0;
        self.active = true;
    }

    pub fn stop(&mut self) {
        self.steps.clear();
        self.current_step = 0;
        self.timer = 0.0;
        self.active = false;
    }

    pub fn update(&mut self, delta_time: f32) {
        if !self.active || self.steps.is_empty() { return; }

        self.timer += delta_time;

        if self.timer >= STEP_INTERVAL {
            self.timer -= STEP_INTERVAL;
            self.current_step += 1;
            if self.current_step >= self.steps.len() {
                self.current_step = 0;
            }
        }
    }

    pub fn current_frame(&self) -> &[Point] {
        if self.steps.is_empty() { return &[]; }
        &self.steps[self.current_step]
    }
}
