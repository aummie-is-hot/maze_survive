mod ui;
mod utils;

mod screen1;
mod screen2;
mod shop;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Escape the Mogger".to_owned(),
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
    let mut money = 0;
    let mut escapes = 0;
    let mut spray_bought = false;
    let mut hammer_bought = false;
    let mut surgery_bought = false;
    let mut peptides_bought = false;

    loop {
        match current_screen.as_str() {
            "screen1" => {
                (current_screen, money, escapes) = screen1::run(money, escapes, spray_bought, hammer_bought, surgery_bought, peptides_bought).await;
            }
            "screen2" => {
                current_screen = screen2::run(money, escapes).await;
            }
            "shop" if escapes > 0 => {
                (current_screen, money, spray_bought, hammer_bought, surgery_bought, peptides_bought) =
                    shop::run(money, escapes, spray_bought, hammer_bought, surgery_bought, peptides_bought).await;
            }
            _ => break,
        };
        next_frame().await;
    }
}
