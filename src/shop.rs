use crate::ui::image_button::ImageButton;
use crate::ui::label::Label;
use crate::ui::text_button::TextButton;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

pub async fn run(mut money: i32, items: &mut [(&str, i32, bool)]) -> (String, i32, bool) {
    let tm = TextureManager::new();
    tm.preload_all(&["assets/button.png", "assets/button_hover.png"]).await;

    let x = screen_width() / 2.0 - 270.0;
    let mut title = Label::new("SHOP", x, 125.0, 56);
    title.with_colors(WHITE, None);
    let mut balance = Label::new(format!("Coins: {}", money), x, 180.0, 30);
    balance.with_colors(GOLD, None);

    let mut buttons = Vec::new();
    for (i, &(name, price, owned)) in items.iter().enumerate() {
        let y = 225.0 + i as f32 * 70.0;
        let text = if owned {
            format!("{name}  -  Owned")
        } else {
            format!("{name}  -  {price} coins")
        };
        let mut button = TextButton::new(x, y, 540.0, 55.0, text, WHITE, GOLD, 26);
        button.with_text_color(BLACK);
        buttons.push(button);
    }

    let btn_back = ImageButton::from_preload(
        x,
        225.0 + items.len() as f32 * 70.0 + 40.0,
        240.0,
        54.0,
        tm.get_preload("assets/button.png").unwrap(),
        tm.get_preload("assets/button_hover.png").unwrap(),
    );

    loop {
        clear_background(DARKGRAY);
        title.draw();
        balance.draw();

        for (i, button) in buttons.iter_mut().enumerate() {
            let (name, price, owned) = items[i];
            button.enabled = !owned && money >= price;
            if button.click() {
                money -= price;
                items[i].2 = true;
                button.set_text(format!("{name}  -  Owned"));
                balance.set_text(format!("Coins: {money}"));
            }
        }

        if btn_back.click() || is_key_pressed(KeyCode::Escape) {
            return ("screen2".to_string(), money, true);
        }
        next_frame().await;
    }
}
