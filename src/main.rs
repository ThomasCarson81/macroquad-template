#![windows_subsystem = "windows"]

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "{{project-name}}".to_string(),
        window_width: 600,
        window_height: 400,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(BLACK);

        draw_text("Hello, Macroquad!", 20.0, 40.0, 30.0, WHITE);

        next_frame().await;
    }
}
