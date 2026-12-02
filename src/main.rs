/*
By: <Your Name Here>
Date: 2026-12-02
Program Details: <Program Description Here>
*/

mod ui;
mod utils;
use macroquad::input::KeyCode;
use crate::utils::collision::check_collision;
 use crate::ui::image_button::ImageButton;
use macroquad::prelude::*;
use crate::ui::label::Label;
use crate::ui::still_image::StillImage;
use crate::ui::text_button::TextButton;
 use crate::utils::preload_image::TextureManager;
/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "maze_survive".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {

    
     let tm = TextureManager::new();
      tm.preload_with_loading_screen(&["assets/chico.png","assets/maze.png"], None, None).await;
    
      let mut  img_player = StillImage::from_preload(
        tm.get_preload("assets/chico.png").unwrap(),
        25.0,
        25.0,
        0.0,
        0.0,
        true,
        1.0,
    );
      let img_background = StillImage::from_preload(
        tm.get_preload("assets/maze.png").unwrap(),
        1024.0,
        768.0,
        0.0,
        0.0,
        true,
        1.0,
    );
     
    
    // Speed of movement in pixels per second
const MOVE_SPEED: f32 = 200.0;

loop {
    clear_background(WHITE);

    // Direction to move in
    let mut move_dir = vec2(0.0, 0.0);

    // Keyboard input
    if is_key_down(KeyCode::D) {
        move_dir.x += 1.0;
    }
    if is_key_down(KeyCode::A) {
        move_dir.x -= 1.0;
    }
    if is_key_down(KeyCode::S) {
        move_dir.y += 1.0;
    }
    if is_key_down(KeyCode::W) {
        move_dir.y -= 1.0;
    }

    // Normalize the movement to prevent faster diagonal movement
    if move_dir.length() > 0.0 {
        move_dir = move_dir.normalize();
    }

    // Apply movement based on frame time
    let movement = move_dir * MOVE_SPEED * get_frame_time();

    // Save old position in case of collision
    let old_pos = img_player.pos();

    // Move X first
    if movement.x != 0.0 {
        img_player.set_x(img_player.get_x() + movement.x);
        if check_collision(&img_player, &img_background, 1) {
            img_player.set_x(old_pos.x); // Undo if collision happens
        }
    }

    // Move Y next
    if movement.y != 0.0 {
        img_player.set_y(img_player.get_y() + movement.y);
        if check_collision(&img_player, &img_background, 1)  {
            img_player.set_y(old_pos.y); // Undo if collision happens
        }
    }
    img_background.draw();
    img_player.draw();
    next_frame().await;
}

}
