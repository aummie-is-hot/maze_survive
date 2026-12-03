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
use crate::ui::still_image::{self, StillImage};
use crate::ui::text_button::TextButton;
 use crate::utils::preload_image::TextureManager;
 use crate::ui::messagebox::MessageBox;
/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "escape the mogger".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}
fn chase(
    still_image: &mut StillImage,
    target: &StillImage,
    walls: &StillImage,
    speed: &mut f32,
    burst_timer: &mut f32,
    spotted: &mut bool,
) {
    let old_x = still_image.get_x();
    let old_y = still_image.get_y();
    let in_range_x = (still_image.get_x() - target.get_x()).abs();
    let in_range_y = (still_image.get_y() - target.get_y()).abs();

    let away = (in_range_x * in_range_x + in_range_y * in_range_y).sqrt();

    if away <= 500.0 {
        // First frame he sees you: trigger the 3-second speed burst
        if !*spotted {
            *spotted = true;
            *burst_timer = 3.0;
        }

        if *burst_timer > 0.0 {
            *burst_timer -= get_frame_time();
            *speed = 350.0; // Fast speed for the first 3 seconds
        } else {
            *speed = 200.0; // Normal chase speed after 3 seconds
        }

        still_image.set_x(old_x + (target.get_x() - old_x).signum() * *speed * get_frame_time());
        still_image.set_y(old_y + (target.get_y() - old_y).signum() * *speed * get_frame_time());
    } else {
        // Reset when out of range so he bursts again next time he sees you
        *spotted = false;
        *burst_timer = 0.0;
        *speed = 200.0;
    }
}
#[macroquad::main(window_conf)]

async fn main() {
let mut info_box = MessageBox::info("You Got Mogged", "The mogger caught you. ");

    
     let tm = TextureManager::new();
      tm.preload_with_loading_screen(&["assets/chico.png","assets/mogger.png","assets/party_maze_full.png","assets/party_maze_walls_transparent.png",], None, None).await;
    
      let mut  img_player = StillImage::from_preload(
        tm.get_preload("assets/chico.png").unwrap(),
        50.0,
        50.0,
        300.0,
        100.0,
        true,
        1.0,
    );
      let img_background = StillImage::from_preload(
        tm.get_preload("assets/party_maze_full.png").unwrap(),
        4000.0,
        4000.0,
        0.0,
        0.0,
        true,
        1.0,
    );
      let img_background_walls = StillImage::from_preload(
        tm.get_preload("assets/party_maze_walls_transparent.png").unwrap(),
        4000.0,
        4000.0,
        0.0,
        0.0,
        true,
        1.0,
    );
     let mut img_mogger = StillImage::from_preload(
        tm.get_preload("assets/mogger.png").unwrap(),
        50.0,
        50.0,
        700.0,
        600.0,
        true,
        1.0,
    );
    
    
    // Speed of movement in pixels per second
const MOVE_SPEED: f32 = 400.0;
let mut burst_timer: f32 = 0.0;
let mut mogger_speed: f32 = 200.0;
let mut spotted: bool = false;
loop {
    clear_background(WHITE);
  
chase(
    &mut img_mogger,
    &img_player,
    &img_background_walls,
    &mut mogger_speed,
    &mut burst_timer,
    &mut spotted,
);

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
        if check_collision(&img_player, &img_background_walls, 1) {
            img_player.set_x(old_pos.x); // Undo if collision happens
        }
    }
if check_collision(&img_player, &img_mogger, 1) {
        info_box.show(); 
        img_mogger.set_x(600.0);
        img_mogger.set_y(600.0);
        img_player.set_x(300.0);
        img_player.set_y(100.0);
    }
    // Move Y next
    if movement.y != 0.0 {
        img_player.set_y(img_player.get_y() + movement.y);
        if check_collision(&img_player, &img_background_walls, 1)  {
            img_player.set_y(old_pos.y); // Undo if collision happens
        }
    }
     

        // Center camera on player (using 50.0 since player width/height is 50.0)
        let player_center = img_player.pos() + vec2(25.0, 25.0);
        // Replace Camera2D::from_display_rect(...) with this:
let mut cam = Camera2D {
    target: player_center,
    zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),
    ..Default::default()
};
        cam.target = player_center;
 set_camera(&cam);
        img_background.draw();
        img_background_walls.draw();
        img_player.draw();
        img_mogger.draw();
   set_default_camera();
        info_box.draw();
    next_frame().await;
}

}
// escape the mogger hullo and your a kid and you must ascend to survive and escape being able to find a hammer and peptides and surgines
// make it so when the mogger hits a wall it has code to navigate walls. Make the mogger also move at 50 speed but when it sees you it goes fast and when it gets out of range of 
//you it slows back down and goes into seeking mode


// chatgpt propmt to make the background image
// make me a scifi horror maze background one image as the floor textures and the
// decoration and stuff and the other image the walls for the maze with rooms and corridors and such and make the walls and background image line up together properly