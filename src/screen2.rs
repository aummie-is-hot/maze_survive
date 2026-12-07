use macroquad::prelude::*;
use crate::ui::text_button::TextButton;
use crate::ui::grid::draw_grid;
    use crate::ui::label::Label;
pub async fn run() -> String {
      let mut btn_start = TextButton::new(
        425.0,
        300.0,
        200.0,
        60.0,
        "START",
        WHITE,
        RED,
        30
    );
     let mut btn_exit = TextButton::new(
        425.0,
        380.0,
        200.0,
        60.0,
        "EXIT",
        WHITE,
        RED,
        30
    );
let mut lbl_title = Label::new("ESCAPE THE MOGGER", 250.0, 100.0, 80,);
 lbl_title.with_colors(WHITE, Some(DARKGRAY));
 btn_start.with_text_color(BLACK); // Sets the normal text color
    btn_start.with_hover_text_color(WHITE);
     btn_exit.with_text_color(BLACK); // Sets the normal text color
    btn_exit.with_hover_text_color(WHITE);
    loop {
        clear_background(DARKGRAY);
        draw_grid(50.0, GOLD);
        lbl_title.draw();

       if btn_start.click() {
            return "screen1".to_string();
        }
        if btn_exit.click() {
            return "break".to_string();
        }
        
        next_frame().await;
    }
}