use macroquad::prelude::*;

mod physics;
mod render;
mod sound;
mod stages;
use physics::{Game, Scene};
#[cfg(test)]
use physics::{collides_with_wall, find_tile, paired_portal, tile_at, tile_center, RetryReason};
use render::draw_world;
use sound::SoundBank;
#[cfg(test)]
use stages::STAGES;

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 600.0;
const TILE: f32 = 40.0;
const MAZE_X: f32 = 60.0;
const MAZE_Y: f32 = 115.0;
const PLAYER_RADIUS: f32 = 12.0;
const PLAYER_SPEED: f32 = 180.0;
const TIME_LIMIT: f32 = 60.0;
const CELEBRATION_DURATION: f32 = 8.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Portal Labyrinth".to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        ..Default::default()
    }
}

fn update(game: &mut Game) {
    if game.scene != Scene::Playing && !game.is_final_victory() && is_key_pressed(KeyCode::Enter) {
        game.continue_after_end();
        return;
    }

    let mut direction = Vec2::ZERO;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        direction.x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        direction.x += 1.0;
    }
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        direction.y -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        direction.y += 1.0;
    }
    game.tick(direction, get_frame_time());
}

#[macroquad::main(window_conf)]
async fn main() {
    let sounds = SoundBank::new().await;
    let mut game = Game::new();
    loop {
        update(&mut game);
        for cue in game.take_sound_cues() {
            sounds.play(cue);
        }
        if game.should_exit() {
            break;
        }
        clear_background(Color::from_rgba(16, 24, 32, 255));
        let scale = (screen_width() / WIDTH).min(screen_height() / HEIGHT);
        let viewport_width = (WIDTH * scale) as i32;
        let viewport_height = (HEIGHT * scale) as i32;
        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, HEIGHT, WIDTH, -HEIGHT));
        camera.viewport = Some((
            (screen_width() as i32 - viewport_width) / 2,
            (screen_height() as i32 - viewport_height) / 2,
            viewport_width,
            viewport_height,
        ));
        set_camera(&camera);
        draw_world(&game);
        set_default_camera();
        next_frame().await;
    }
}

#[cfg(test)]
mod tests;
