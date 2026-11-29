use crate::points::Point;

const CUT: f32 = 0.25;

fn copy_points(points: &[Point]) -> Vec<Point> {
    points.iter().map(|p| Point { x: p.x, y: p.y }).collect()
}

pub fn chaikin(points: &[Point]) -> Vec<Point> {
    let n = points.len();
    if n < 3 {
        return copy_points(points);
    }

    let mut result = Vec::with_capacity(2 * n - 2);
    result.push(Point { x: points[0].x, y: points[0].y });

    for (i, pair) in points.windows(2).enumerate() {
        if i != 0 {
            result.push(Point {
                x: (1.0 - CUT) * pair[0].x + CUT * pair[1].x,
                y: (1.0 - CUT) * pair[0].y + CUT * pair[1].y,
            });
        }
        if i != n - 2 {
            result.push(Point {
                x: CUT * pair[0].x + (1.0 - CUT) * pair[1].x,
                y: CUT * pair[0].y + (1.0 - CUT) * pair[1].y,
            });
        }
    }

    let last = &points[n - 1];
    result.push(Point { x: last.x, y: last.y });
    result
}

pub fn generate_steps(points: &[Point], iterations: usize) -> Vec<Vec<Point>> {
    let mut steps = vec![copy_points(points)];

    for _ in 0..iterations {
        let next = chaikin(steps.last().unwrap());
        steps.push(next);
    }

    steps
}

#[cfg(test)]
mod tests {
    include!("test.rs");
}

