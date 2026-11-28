use crate::points::Point;

pub fn chaikin(points: &[Point]) -> Vec<Point> {
    let mut result = Vec::new();

    for pair in points.windows(2) {
        let middle = Point {
            x: (pair[0].x + pair[1].x) / 2.0,
            y: (pair[0].y + pair[1].y) / 2.0,
        };
        result.push(middle);
    }

    result
}
