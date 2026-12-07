mod ui;
mod utils;

mod screen1;
mod screen2;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Program Name".to_owned(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut current_screen = "screen2".to_string();
    let mut last_switch = get_time() - 0.02;

    loop {
        if get_time() - last_switch > 0.01 {
            current_screen = match current_screen.as_str() {
                "screen1" => screen1::run().await,
                "screen2" => screen2::run().await,
                _ => break,
            };
            last_switch = get_time();
        }
        next_frame().await;
    }
}