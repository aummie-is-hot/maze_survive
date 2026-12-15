use crate::ui::image_button::ImageButton;
use crate::ui::label::Label;
use crate::ui::messagebox::MessageBox;
use crate::ui::text_button::TextButton;
use crate::utils::preload_image::TextureManager;
use macroquad::prelude::*;

pub async fn run(
    mut money: i32,
    escapes: i32,
    mut spray_bought: bool,
    mut hammer_bought: bool,
    mut surgery_bought: bool,
    mut peptides_bought: bool,
) -> (String, i32, bool, bool, bool, bool) {
    let tm = TextureManager::new();
    tm.preload_all(&["assets/button.png", "assets/button_hover.png"]).await;

    let x = screen_width() / 2.0 - 330.0;
    let mut title = Label::new("SHOP", x, 125.0, 56);
    title.with_colors(WHITE, None);
    let mut balance = Label::new(format!("Coins: {money}"), x, 180.0, 30);
    balance.with_colors(GOLD, None);
    let mut counter = Label::new(format!("Escapes: {escapes}"), x + 340.0, 180.0, 30);
    counter.with_colors(GOLD, None);

    let mut info_box = MessageBox::info("", "");
    let mut closing_info = false;
    let mut surgery_clicks = 0;

    let spray_price = 100;
    let mut btn_spray = TextButton::new(
        x,
        225.0,
        540.0,
        55.0,
        format!("Based Bodyworks Spray  -  {spray_price} coins"),
        WHITE,
        GOLD,
        26,
    );
    let mut spray_info = TextButton::new(x + 555.0, 225.0, 105.0, 55.0, "Info", WHITE, GOLD, 26);
    btn_spray.with_text_color(BLACK);
    spray_info.with_text_color(BLACK);
    if spray_bought {
        btn_spray.set_text("Based Bodyworks Spray  -  Owned");
    }

    let hammer_price = 1000;
    let mut btn_hammer = TextButton::new(x, 295.0, 540.0, 55.0, format!("Hammer  -  {hammer_price} coins"), WHITE, GOLD, 26);
    let mut hammer_info = TextButton::new(x + 555.0, 295.0, 105.0, 55.0, "Info", WHITE, GOLD, 26);
    btn_hammer.with_text_color(BLACK);
    hammer_info.with_text_color(BLACK);
    if hammer_bought {
        btn_hammer.set_text("Hammer  -  Owned");
    }

    let surgery_price = 5000;
    let mut btn_surgery = TextButton::new(x, 365.0, 540.0, 55.0, format!("Surgery  -  {surgery_price} coins"), WHITE, GOLD, 26);
    let mut surgery_info = TextButton::new(x + 555.0, 365.0, 105.0, 55.0, "Info", WHITE, GOLD, 26);
    btn_surgery.with_text_color(BLACK);
    surgery_info.with_text_color(BLACK);
    if surgery_bought {
        btn_surgery.set_text("Surgery  -  Owned");
    }

    let peptides_price = 6000;
    let mut btn_peptides = TextButton::new(x, 435.0, 540.0, 55.0, format!("Peptides  -  {peptides_price} coins"), WHITE, GOLD, 26);
    let mut peptides_info = TextButton::new(x + 555.0, 435.0, 105.0, 55.0, "Info", WHITE, GOLD, 26);
    btn_peptides.with_text_color(BLACK);
    peptides_info.with_text_color(BLACK);
    if peptides_bought {
        btn_peptides.set_text("Peptides  -  Owned");
    }

    let mut btn_back = ImageButton::from_preload(
        x,
        545.0,
        240.0,
        54.0,
        tm.get_preload("assets/button.png").unwrap(),
        tm.get_preload("assets/button_hover.png").unwrap(),
    );

    loop {
        clear_background(DARKGRAY);
        title.draw();
        balance.draw();
        counter.draw();

        let can_click = !info_box.is_visible() && !closing_info;

        btn_spray.enabled = can_click && !spray_bought && money >= spray_price;
        if btn_spray.click() {
            money -= spray_price;
            spray_bought = true;
            btn_spray.set_text("Based Bodyworks Spray  -  Owned");
            balance.set_text(format!("Coins: {money}"));
        }
        spray_info.enabled = can_click;
        if spray_info.click() {
            info_box = MessageBox::info("Based Bodyworks Spray", "Doubles your sprint from 1 to 2 seconds. Unlocks LTN.");
            info_box.show();
        }

        btn_hammer.enabled = can_click && !hammer_bought && money >= hammer_price;
        if btn_hammer.click() {
            money -= hammer_price;
            hammer_bought = true;
            btn_hammer.set_text("Hammer  -  Owned");
            balance.set_text(format!("Coins: {money}"));
        }
        hammer_info.enabled = can_click;
        if hammer_info.click() {
            info_box = MessageBox::info("Hammer", "Adds 100 speed to walking and sprinting. Unlocks HTN.");
            info_box.show();
        }

        btn_surgery.enabled = can_click && !surgery_bought && money >= surgery_price;
        if btn_surgery.click() {
            money -= surgery_price;
            surgery_bought = true;
            btn_surgery.set_text("Surgery  -  Owned");
            balance.set_text(format!("Coins: {money}"));
        }
        surgery_info.enabled = can_click;
        if surgery_info.click() {
            surgery_clicks += 1;
            if surgery_clicks == 3 {
                money += 10_000;
                surgery_clicks = 0;
                balance.set_text(format!("Coins: {money}"));
                info_box = MessageBox::info("Cheat activated", "+10,000 coins!");
            } else {
                info_box = MessageBox::info("Surgery", "Adds 150 speed to walking and sprinting. Unlocks Chad.");
            }
            info_box.show();
        }

        btn_peptides.enabled = can_click && !peptides_bought && money >= peptides_price;
        if btn_peptides.click() {
            money -= peptides_price;
            peptides_bought = true;
            btn_peptides.set_text("Peptides  -  Owned");
            balance.set_text(format!("Coins: {money}"));
        }
        peptides_info.enabled = can_click;
        if peptides_info.click() {
            info_box = MessageBox::info("Peptides", "Adds 400 speed to walking and sprinting. Unlocks True Adam (Chico).");
            info_box.show();
        }

        btn_back.enabled = can_click;
        if btn_back.click() || (can_click && is_key_pressed(KeyCode::Escape)) {
            return ("screen2".to_string(), money, spray_bought, hammer_bought, surgery_bought, peptides_bought);
        }

        // Ignore the mouse release after closing Info so it can't buy an item.
        if info_box.draw().is_some() {
            closing_info = true;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            closing_info = false;
        }
        next_frame().await;
    }
}
