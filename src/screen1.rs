/*
By: <Your Name Here>
Date: 2026-12-02
Program Details: <Program Description Here>
*/
use crate::ui::messagebox::MessageBox;
use crate::ui::still_image::StillImage;
use crate::utils::collision::check_collision;
use crate::utils::preload_image::TextureManager;
use macroquad::input::KeyCode;
use macroquad::prelude::*;
use miniquad::date;

fn chase(
    still_image: &mut StillImage,
    target: &StillImage,
    walls: &StillImage,
    speed: &mut f32,
    burst_timer: &mut f32,
    spotted: &mut bool,
    been_away: &mut f32,
    velocity_x: &mut f32,
    velocity_y: &mut f32,
    speed_up: &mut f32,
) {
    rand::srand(date::now() as u64);
    let old_x = still_image.get_x();
    let old_y = still_image.get_y();
    let in_range_x = (still_image.get_x() - target.get_x()).abs();
    let in_range_y = (still_image.get_y() - target.get_y()).abs();

    let away = (in_range_x * in_range_x + in_range_y * in_range_y).sqrt();
    if *been_away >= 10.0 {
        let random_float = rand::gen_range(0.0, 1.0);

        *speed_up = 5.0;
        if random_float == 1.0 {
            still_image.set_x(target.get_x() - 200.0);
            still_image.set_y(target.get_y() - 200.0);
        } else {
            still_image.set_x(target.get_x() + 200.0);
            still_image.set_y(target.get_y() + 200.0);
        }

        *been_away = 0.0;
    }
    if away <= 500.0 {
        let dt = get_frame_time();

        // Calculate direction towards player
        let direction_x = (target.get_x() - old_x) / away;
        let direction_y = (target.get_y() - old_y) / away;

        // Calculate desired velocity
        let desired_x = direction_x * *speed;
        let desired_y = direction_y * *speed;

        // How quickly Mogger can change direction
        let turn_speed = 15.0;

        // Gradually adjust velocity instead of instantly turning
        *velocity_x += (desired_x - *velocity_x) * (turn_speed * dt).min(1.0);
        *velocity_y += (desired_y - *velocity_y) * (turn_speed * dt).min(1.0);

        // Apply movement
        still_image.set_x(old_x + *velocity_x * dt);
        still_image.set_y(old_y + *velocity_y * dt);

        if *burst_timer > 0.0 {
            *burst_timer -= get_frame_time();
            *speed = 350.0;
        } else {
            *speed = 300.0;
        }

        *speed_up += get_frame_time();
        if *speed_up >= 5.0 {
            let random_speed_chance = rand::gen_range(0.0, 10.0);
            if random_speed_chance >= 8.0 {
                *speed = 480.0;
            } else {
                *speed = 400.0;
            }
        }
        if *speed_up >= 8.0 {
            *speed = 300.0;
            *speed_up = 0.0;
        }
        if !*spotted {
            *spotted = true;
            *burst_timer = 3.0;
        }
    } else {
        *been_away += get_frame_time();
        *spotted = false;
        *burst_timer = 0.0;
        *speed = 300.0;
    }
}

pub async fn run(money: i32, shop_unlocked: bool) -> (String, i32, bool) {
    let mut info_box = MessageBox::info("You Got Mogged", "The mogger caught you. ");
    let mut speed_up = 0.0;
    let mut been_away = 0.0;
    let tm = TextureManager::new();
    tm.preload_with_loading_screen(
        &[
            "assets/chico.png",
            "assets/mogger.png",
            "assets/party_maze_full.png",
            "assets/party_maze_walls_transparent.png",
        ],
        None,
        None,
    )
    .await;

    let mut img_player = StillImage::from_preload(tm.get_preload("assets/chico.png").unwrap(), 50.0, 50.0, 300.0, 100.0, true, 1.0);
    let img_background = StillImage::from_preload(tm.get_preload("assets/party_maze_full.png").unwrap(), 4000.0, 4000.0, 0.0, 0.0, true, 1.0);
    let img_background_walls = StillImage::from_preload(
        tm.get_preload("assets/party_maze_walls_transparent.png").unwrap(),
        4000.0,
        4000.0,
        0.0,
        0.0,
        true,
        1.0,
    );
    let mut img_mogger = StillImage::from_preload(tm.get_preload("assets/mogger.png").unwrap(), 50.0, 50.0, 700.0, 600.0, true, 1.0);

    // Speed of movement in pixels per second
    let mut MOVE_SPEED: f32 = 400.0;
    let mut burst_timer: f32 = 0.0;
    let mut mogger_speed: f32 = 200.0;
    let mut spotted: bool = false;
    let mut velocity_x: f32 = 0.0;
    let mut velocity_y: f32 = 0.0;
    let mut speed_boost_timer: f32 = 50.0;

    // Golden box in the bottom right of the 4000 x 4000 maze.
    let golden_box = Rect::new(3574.0, 3773.0, 128.0, 94.0);

    loop {
        if is_key_pressed(KeyCode::Escape) {
            return ("screen2".to_string(), money, shop_unlocked);
        }
        clear_background(WHITE);

        chase(
            &mut img_mogger,
            &img_player,
            &img_background_walls,
            &mut mogger_speed,
            &mut burst_timer,
            &mut spotted,
            &mut been_away,
            &mut velocity_x,
            &mut velocity_y,
            &mut speed_up,
        );
        println!("{}", speed_boost_timer);

        // Direction to move in
        let mut move_dir = vec2(0.0, 0.0);

        // Keyboard input
        if is_key_down(KeyCode::D) {
            move_dir.x += 1.0;
        }
        if is_key_down(KeyCode::LeftShift) {
            if speed_boost_timer >= 0.0 {
                speed_boost_timer -= 1.0;
                MOVE_SPEED = 600.0;
            } else {
              
                MOVE_SPEED = 400.0;
            }
        }else {
            speed_boost_timer += 1.0;
            MOVE_SPEED = 400.0;
            if speed_boost_timer >= 50.0 {
                // Adjust the threshold as needed
                speed_boost_timer = 50.0; // Cap the timer at 10 seconds
            }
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
        // Move Y next
        if movement.y != 0.0 {
            img_player.set_y(img_player.get_y() + movement.y);
            if check_collision(&img_player, &img_background_walls, 1) {
                img_player.set_y(old_pos.y); // Undo if collision happens
            }
        }

        let player_box = Rect::new(img_player.get_x(), img_player.get_y(), 50.0, 50.0);
        if player_box.overlaps(&golden_box) {
            return ("shop".to_string(), money + 100, true);
        }

        if check_collision(&img_player, &img_mogger, 1) {
            info_box.show();
            img_mogger.set_x(600.0);
            img_mogger.set_y(600.0);
            img_player.set_x(300.0);
            img_player.set_y(100.0);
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
// make there a chance benjamin netenyahu telports into the maze with 20 idf soldiers that speed blitz you
