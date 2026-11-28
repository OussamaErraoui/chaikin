use crate::points::Point;

pub fn chaikin(points: &[Point]) -> Vec<Point> {
    if points.len() < 3 {
        return points.iter().map(|p| Point { x: p.x, y: p.y }).collect();
    }

    let mut result = vec![Point { x: points[0].x, y: points[0].y }];

    for pair in points.windows(2) {
        result.push(Point {
            x: (2.0 * pair[0].x + pair[1].x) / 3.0,
            y: (2.0 * pair[0].y + pair[1].y) / 3.0,
        });
        result.push(Point {
            x: (pair[0].x + 2.0 * pair[1].x) / 3.0,
            y: (pair[0].y + 2.0 * pair[1].y) / 3.0,
        });
    }

    let last = &points[points.len() - 1];
    result.push(Point { x: last.x, y: last.y });
    result
}
