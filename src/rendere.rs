use macroquad::prelude::*;
use crate::points::Point;

const DUSTY: Color=Color::from_rgba(213,138,148,255);

pub fn draw_points(points: &[Point]){
    for p in points{
        draw_circle(p.x,p.y,3.0,DUSTY);
    }
}

pub fn draw_lines(points: &[Point]){
    for p in points.windows(2){
        let fstp=&p[0];
        let snd=&p[1];
        draw_line(fstp.x, fstp.y, snd.x, snd.y, 2.2, DUSTY);
    }
}

// pub fn draw_curve(points: &[Point]){
//     for p in points.windows(2){
//         let fstp=&p[0];
//         let snd=&p[1];
//         draw_line(fstp.x, fstp.y, snd.x, snd.y, 2.0, RED);
//     }
// }