use macroquad::prelude::*;

mod points;
mod input;
mod rendere;

use points::Point;

fn window_conf() -> Conf {
    Conf { window_title: "Chaikin by OKM :>".to_string(), window_width: 900, window_height: 600, ..Default::default() }
}

#[macroquad::main(window_conf)]
async fn main() {

//haradcode part, m gonna remove it later, i just test the curving render here :>
// let cp = vec![
//     Point { x: 100.0, y: 300.0 },
//     Point { x: 250.0, y: 100.0 },
//     Point { x: 450.0, y: 400.0 },
//     Point { x: 700.0, y: 200.0 },
// ];

    let mut points: Vec<Point>= Vec::new();
    loop {

        // clear_background(BLACK);
        input::input_handling(&mut points);
        rendere::draw_lines(&points);
        rendere::draw_points(&points);
        // rendere::draw_curve(&cp);
        draw_text("Click to place points", 16.0, 24.0, 22.0,WHITE);
        draw_text(&format!("points counter:) -> :{}",points.len()), 16.0, 50.0, 22.0, WHITE);
        if is_key_pressed(KeyCode::Escape){
            break;
        }

        //this part is gonna be 4 animation;
        //guys, now had lpart when u click enter u're gonna get a msg in the terminal which is bellow,
        if is_key_pressed(KeyCode::Enter) && !points.is_empty() {
            println!("animation udkshi");
        }
        next_frame().await;
    }
}

// #D58A94 (plz dn't remove it, i didn't put it here by mistake :>)