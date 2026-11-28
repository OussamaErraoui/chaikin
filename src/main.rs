use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf { window_title: "Chaikin".to_string(), window_width: 900, window_height: 600, ..Default::default() }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_text("Click to place points", 16.0, 24.0, 22.0, WHITE);
        next_frame().await;
    }
}
