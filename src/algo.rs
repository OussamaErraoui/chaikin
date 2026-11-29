use crate::points::Point;

pub fn chaikin(points: &[Point]) -> Vec<Point> {
    if points.len() < 3 { return points.to_vec(); }
    let mut result = vec![points[0]];

    for i in 1..points.len() - 1 {
        let previous = &points[i - 1];
        let current = &points[i];
        let next = &points[i + 1];

        result.push(Point {
            x: 0.25 * previous.x + 0.75 * current.x,
            y: 0.25 * previous.y + 0.75 * current.y,
        });
        result.push(Point {
            x: 0.75 * current.x + 0.25 * next.x,
            y: 0.75 * current.y + 0.25 * next.y,
        });
    }

    result.push(points[points.len() - 1]);
    result
}

pub fn generate_steps(points: &[Point], iterations: usize) -> Vec<Vec<Point>> {
    let mut steps = vec![points.to_vec()];

    for _ in 0..iterations {
        let next = chaikin(&steps[steps.len() - 1]);
        steps.push(next);
    }

    steps
}

#[cfg(test)]
mod tests {
    include!("test.rs");
}
