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
    let mut shop_unlocked = false;

    // Item name, price, owned. Add more shop items here.
    let mut items = [("Based Bodyworks Spray", 100, false), ("Hammer", 200, false), ("Peptides", 300, false)];

    loop {
        (current_screen, money, shop_unlocked) = match current_screen.as_str() {
            "screen1" => screen1::run(money, shop_unlocked).await,
            "screen2" => screen2::run(money, shop_unlocked).await,
            "shop" if shop_unlocked => shop::run(money, &mut items).await,
            _ => break,
        };
        next_frame().await;
    }
}
