use macroquad::prelude::*;
use crate::points::Point;

const DUSTY: Color=Color::from_rgba(213,138,148,255);

pub fn draw_points(points: &[Point]){
    for p in points{
        draw_circle(p.x,p.y,3.0,DUSTY);
    }
}