use crate::ui::label::Label;
use crate::ui::text_button::TextButton;
use macroquad::prelude::*;

fn centered_label(text: &str, y: f32, size: u16, color: Color) -> Label {
    let x = (screen_width() - measure_text(text, None, size, 1.0).width) / 2.0;
    let mut label = Label::new(text, x, y, size);
    label.with_colors(color, None);
    label
}

pub async fn run(money: i32, shop_unlocked: bool) -> (String, i32, bool) {
    let x = screen_width() / 2.0 - 130.0;
    let title = centered_label("ESCAPE THE MOGGER", 150.0, 64, WHITE);
    let balance = centered_label(&format!("Coins: {money}"), 205.0, 30, GOLD);
    let controls = centered_label("WASD: Move     Shift: Sprint     Esc: Menu", 620.0, 25, WHITE);
    let hint = centered_label("Reach the golden box to unlock the shop.", 550.0, 24, GOLD);

    let mut btn_start = TextButton::new(x, 265.0, 260.0, 60.0, "START", GOLD, ORANGE, 30);
    let mut btn_shop = TextButton::new(x, 345.0, 260.0, 60.0, "SHOP", WHITE, GOLD, 30);
    let mut btn_exit = TextButton::new(x, 425.0, 260.0, 60.0, "EXIT", WHITE, RED, 30);
    btn_start.with_text_color(BLACK);
    btn_shop.with_text_color(BLACK);
    btn_exit.with_text_color(BLACK).with_hover_text_color(WHITE);
    btn_shop.enabled = shop_unlocked;

    loop {
        clear_background(DARKGRAY);
        title.draw();
        balance.draw();
        controls.draw();

        if btn_start.click() {
            return ("screen1".to_string(), money, shop_unlocked);
        }
        if btn_shop.click() {
            return ("shop".to_string(), money, shop_unlocked);
        }
        if !shop_unlocked {
            // Small lock on the disabled shop button.
            draw_rectangle_lines(x + 28.0, 362.0, 14.0, 16.0, 6.0, DARKGRAY);
            draw_rectangle(x + 24.0, 372.0, 22.0, 16.0, DARKGRAY);
            draw_rectangle(x + 33.0, 377.0, 4.0, 6.0, GOLD);
            hint.draw();
        }
        if btn_exit.click() {
            return ("break".to_string(), money, shop_unlocked);
        }
        next_frame().await;
    }
}
