use macroquad::prelude::*;

mod points;
mod algo;
mod input;
mod rendere;
mod animation;

use points::Point;
use animation::Animator;


fn window_conf() -> Conf {
    Conf { window_title: "Chaikin by OKM :>".to_string(), window_width: 900, window_height: 600, ..Default::default() }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut points: Vec<Point>= Vec::new();
    let mut animator = Animator::new();
    loop {
        let dt = get_frame_time();
        animator.update(dt);
        if !animator.active {
            input::input_handling(&mut points);
        }
        if animator.active {
            rendere::draw_lines(animator.current_frame());
            rendere::draw_points(&points);
        } else {
            // rendere::draw_lines(&points);
            rendere::draw_points(&points);
        }
        draw_text("Click to place points | Enter to Animate | R to Reset", 16.0, 24.0, 22.0, WHITE);
        draw_text(&format!("Points count: {}", points.len()), 16.0, 50.0, 22.0, WHITE);

        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::R) {
            animator.stop();
            points.clear();
        }
        if is_key_pressed(KeyCode::Enter) && points.len() >= 3 {
            animator.start(&points);
        }

        next_frame().await;
    }
}

// #D58A94 (plz dn't remove it, i didn't put it here by mistake :>)