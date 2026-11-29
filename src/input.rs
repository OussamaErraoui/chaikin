use macroquad::prelude::*;
use crate::points::Point;

pub fn input_handling(points: &mut Vec<Point>){
    if is_mouse_button_pressed(MouseButton::Left){
        let (x,y)=mouse_position();
        // points.push(Point{x,y});
        let already_exists = points.iter().any(|p| p.x == x && p.y == y);
        if !already_exists {
            points.push(Point{x,y});
        }
    }
}
