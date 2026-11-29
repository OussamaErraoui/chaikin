use super::{chaikin, generate_steps};
use crate::points::Point;

fn p(x: f32, y: f32) -> Point {
    Point { x, y }
}

#[test]
fn empty_input() {
    assert_eq!(chaikin(&[]), Vec::<Point>::new());
}

#[test]
fn one_point_stays_the_same() {
    assert_eq!(chaikin(&[p(2.0, 3.0)]), vec![p(2.0, 3.0)]);
}

#[test]
fn two_points_stay_a_straight_line() {
    assert_eq!(chaikin(&[p(0.0, 0.0), p(8.0, 4.0)]), vec![p(0.0, 0.0), p(8.0, 4.0)]);
}

#[test]
fn quarter_and_three_quarter_points() {
    let result = chaikin(&[p(0.0, 0.0), p(8.0, 4.0), p(12.0, 12.0)]);
    assert_eq!(result, vec![
        p(0.0, 0.0), p(2.0, 1.0), p(6.0, 3.0),
        p(9.0, 6.0), p(11.0, 10.0), p(12.0, 12.0),
    ]);
}

#[test]
fn point_count_keeps_endpoints() {
    for n in 3..6 {
        let points: Vec<Point> = (0..n).map(|i| p(i as f32, 0.0)).collect();
        assert_eq!(chaikin(&points).len(), 2 * n);
    }
}

#[test]
fn steps_include_original_and_grow() {
    let points = [p(0.0, 0.0), p(8.0, 4.0), p(12.0, 12.0)];
    let steps = generate_steps(&points, 7);
    assert_eq!(steps.len(), 8);
    assert_eq!(steps[0], points);
    for pair in steps.windows(2) {
        assert!(pair[1].len() > pair[0].len());
    }
}

#[test]
fn short_inputs_never_grow() {
    for points in [vec![], vec![p(1.0, 2.0)], vec![p(1.0, 2.0), p(3.0, 4.0)]] {
        let steps = generate_steps(&points, 7);
        assert_eq!(steps.len(), 8);
        for step in steps {
            assert_eq!(step, points);
        }
    }
}
