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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::points::Point;

    fn p(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    /// Three collinear points — enough for `chaikin` to subdivide.
    fn sample_points() -> Vec<Point> {
        vec![p(0.0, 0.0), p(4.0, 0.0), p(8.0, 0.0)]
    }

    #[test]
    fn test_animator_initial_state() {
        let animator = Animator::new();

        assert!(!animator.active);
        assert_eq!(animator.current_step, 0);
        assert_eq!(animator.timer, 0.0);
        assert!(animator.steps.is_empty());
        // current_frame must return an empty slice, not panic
        assert_eq!(animator.current_frame(), &[] as &[Point]);
    }

    #[test]
    fn test_animator_start_and_step_advance() {
        let mut animator = Animator::new();
        animator.start(&sample_points());

        // After start: active, at step 0, timer reset
        assert!(animator.active);
        assert_eq!(animator.current_step, 0);
        assert_eq!(animator.timer, 0.0);
        // generate_steps(_, 7) produces 8 entries (step 0 … step 7)
        assert_eq!(animator.steps.len(), MAX_ITERATIONS + 1);

        // current_frame at step 0 equals the original control points
        assert_eq!(animator.current_frame(), sample_points().as_slice());

        // One full interval elapses → advance to step 1
        animator.update(STEP_INTERVAL);
        assert_eq!(animator.current_step, 1);
    }

    #[test]
    fn test_animator_loops_after_7_steps() {
        let mut animator = Animator::new();
        animator.start(&sample_points());

        // Drive through all 8 steps (0-7) then one more to wrap → back at 0.
        // 9 updates of STEP_INTERVAL: steps visited are 1,2,3,4,5,6,7,0,1 — but
        // we only need to reach the wrap, so 8 updates land us at step 0 again.
        for _ in 0..(MAX_ITERATIONS + 1) {
            animator.update(STEP_INTERVAL);
        }

        assert_eq!(animator.current_step, 0);
        assert!(animator.active, "animator must stay active after wrapping");
    }

    #[test]
    fn test_animator_inactive_does_not_advance() {
        let mut animator = Animator::new();
        // Do NOT call start — animator stays inactive

        animator.update(1.0);

        assert!(!animator.active);
        assert_eq!(animator.current_step, 0);
        assert_eq!(animator.timer, 0.0);
        assert_eq!(animator.current_frame(), &[] as &[Point]);
    }

    #[test]
    fn test_animator_stop_resets_state() {
        let mut animator = Animator::new();
        animator.start(&sample_points());
        // Advance a bit so state is non-trivial before stop
        animator.update(STEP_INTERVAL);
        assert_eq!(animator.current_step, 1);

        animator.stop();

        assert!(!animator.active);
        assert!(animator.steps.is_empty());
        assert_eq!(animator.current_step, 0);
        assert_eq!(animator.timer, 0.0);
        assert_eq!(animator.current_frame(), &[] as &[Point]);
    }
}
