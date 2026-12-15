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

fn soldier_chase(soldier: &mut StillImage, player: &StillImage, speed: f32) {
    let direction = player.pos() - soldier.pos();
    let distance = direction.length();
    if distance > 0.0 {
        let step = (speed * get_frame_time()).min(distance);
        soldier.set_position(soldier.pos() + direction.normalize() * step);
    }
}

fn chase(
    still_image: &mut StillImage,
    target: &StillImage,
    escapes: i32,
    speed: &mut f32,
    burst_timer: &mut f32,
    spotted: &mut bool,
    been_away: &mut f32,
    velocity_x: &mut f32,
    velocity_y: &mut f32,
    speed_up: &mut f32,
) {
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
    if away == 0.0 {
        return;
    }
    if away <= 500.0 {
        let dt = get_frame_time();

        // Calculate direction towards player
        let direction_x = (target.get_x() - old_x) / away;
        let direction_y = (target.get_y() - old_y) / away;

        // Each escape makes every chase and speed burst a little faster.
        let chase_speed = *speed + escapes as f32 * 3.0;
        let desired_x = direction_x * chase_speed;
        let desired_y = direction_y * chase_speed;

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

pub async fn run(
    money: i32,
    escapes: i32,
    spray_bought: bool,
    hammer_bought: bool,
    surgery_bought: bool,
    peptides_bought: bool,
) -> (String, i32, i32) {
    // Roll once per maze. Only a roll of 5 triggers the event (1 in 100).
    rand::srand((date::now() * 1_000_000.0) as u64);
    let roll =rand::gen_range(1, 101);
    let soldier_event = roll == 5;

    let mut player_image = "assets/sub3.png";
    let mut walk_speed = 400.0;
    let mut boost_length = 1.0;

    if spray_bought {
        player_image = "assets/ltn.png";
        boost_length = 2.0;
    }
    if hammer_bought {
        player_image = "assets/htn.png";
        walk_speed += 100.0;
    }
    if surgery_bought {
        player_image = "assets/chad.png";
        walk_speed += 150.0;
    }
    if peptides_bought {
        player_image = "assets/chico.png";
        walk_speed += 400.0;
    }
    let mut info_box = MessageBox::info("You Got Mogged", "The mogger caught you. ");
    if soldier_event {
        info_box = MessageBox::info("Caught!", "A soldier caught you.");
    }
    let mut speed_up = 0.0;
    let mut been_away = 0.0;
    let tm = TextureManager::new();
    tm.preload_with_loading_screen(
        &[
            player_image,
            "assets/mogger.png",
            "assets/idf.png",
            "assets/netanyahu.png",
            "assets/party_maze_full.png",
            "assets/party_maze_walls_transparent.png",
        ],
        None,
        None,
    )
    .await;

    let mut img_player = StillImage::from_preload(tm.get_preload(player_image).unwrap(), 50.0, 50.0, 300.0, 100.0, true, 1.0);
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
    let portrait = StillImage::from_preload(tm.get_preload("assets/netanyahu.png").unwrap(), 64.0, 72.0, 12.0, 12.0, true, 1.0);
    let mut soldier1 = StillImage::from_preload(tm.get_preload("assets/idf.png").unwrap(), 50.0, 50.0, 3300.0, 750.0, true, 1.0);
    let mut soldier2 = StillImage::from_preload(tm.get_preload("assets/idf.png").unwrap(), 50.0, 50.0, 2100.0, 1700.0, true, 1.0);
    let mut soldier3 = StillImage::from_preload(tm.get_preload("assets/idf.png").unwrap(), 50.0, 50.0, 600.0, 2950.0, true, 1.0);
    let mut soldier4 = StillImage::from_preload(tm.get_preload("assets/idf.png").unwrap(), 50.0, 50.0, 2050.0, 3300.0, true, 1.0);
    let mut soldier5 = StillImage::from_preload(tm.get_preload("assets/idf.png").unwrap(), 50.0, 50.0, 3300.0, 2500.0, true, 1.0);

    let mut burst_timer: f32 = 0.0;
    let mut mogger_speed: f32 = 200.0;
    let mut spotted: bool = false;
    let mut velocity_x: f32 = 0.0;
    let mut velocity_y: f32 = 0.0;
    let mut speed_boost_timer = boost_length;

    // Golden box in the bottom right of the 4000 x 4000 maze.
    let golden_box = Rect::new(3574.0, 3773.0, 128.0, 94.0);

    loop {
        if is_key_pressed(KeyCode::Escape) {
            return ("screen2".to_string(), money, escapes);
        }
        clear_background(WHITE);

        // Direction to move in
        let mut move_dir = vec2(0.0, 0.0);

        // Keyboard input
        if is_key_down(KeyCode::D) {
            move_dir.x += 1.0;
        }
        let mut move_speed = walk_speed;
        if is_key_down(KeyCode::LeftShift) {
            if speed_boost_timer > 0.0 {
                speed_boost_timer -= get_frame_time();
                move_speed += 200.0;
            }
        } else {
            speed_boost_timer = (speed_boost_timer + get_frame_time()).min(boost_length);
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
        // Wait for OK before restarting the chase.
        let playing = !info_box.is_visible();
        if !playing {
            move_dir = vec2(0.0, 0.0);
        }
        let movement = move_dir * move_speed * get_frame_time();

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
            return ("shop".to_string(), money + 100, escapes + 1);
        }

        let mut caught = false;
        if playing && soldier_event {
            soldier_chase(&mut soldier1, &img_player, move_speed);
            soldier_chase(&mut soldier2, &img_player, move_speed);
            soldier_chase(&mut soldier3, &img_player, move_speed);
            soldier_chase(&mut soldier4, &img_player, move_speed);
            soldier_chase(&mut soldier5, &img_player, move_speed);

            caught = check_collision(&img_player, &soldier1, 1)
                || check_collision(&img_player, &soldier2, 1)
                || check_collision(&img_player, &soldier3, 1)
                || check_collision(&img_player, &soldier4, 1)
                || check_collision(&img_player, &soldier5, 1);
        } else if playing {
            chase(
                &mut img_mogger,
                &img_player,
                escapes,
                &mut mogger_speed,
                &mut burst_timer,
                &mut spotted,
                &mut been_away,
                &mut velocity_x,
                &mut velocity_y,
                &mut speed_up,
            );
            caught = check_collision(&img_player, &img_mogger, 1);
        }

        if caught {
            info_box.show();
            soldier1.set_position(vec2(3300.0, 750.0));
            soldier2.set_position(vec2(2100.0, 1700.0));
            soldier3.set_position(vec2(600.0, 2950.0));
            soldier4.set_position(vec2(2050.0, 3300.0));
            soldier5.set_position(vec2(3300.0, 2500.0));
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
        if soldier_event {
            soldier1.draw();
            soldier2.draw();
            soldier3.draw();
            soldier4.draw();
            soldier5.draw();
        } else {
            img_mogger.draw();
        }
        set_default_camera();
        if soldier_event {
            portrait.draw();
        }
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
