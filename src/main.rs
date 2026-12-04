use macroquad::prelude::*;

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 600.0;
const PLAYER_RADIUS: f32 = 15.0;
const PLAYER_SPEED: f32 = 180.0;
const GUIDE: Vec2 = Vec2::new(560.0, 300.0);
const INTERACTION_DISTANCE: f32 = 60.0;
const MAX_HEALTH: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Exploring,
    Dialogue,
    Battle,
    Victory,
    Defeat,
}

struct Game {
    player: Vec2,
    health: i32,
    enemy_health: i32,
    scene: Scene,
}

impl Game {
    fn new() -> Self {
        Self {
            player: vec2(200.0, 300.0),
            health: MAX_HEALTH,
            enemy_health: 6,
            scene: Scene::Exploring,
        }
    }

    fn move_player(&mut self, direction: Vec2, elapsed: f32) {
        let movement = direction.normalize_or_zero() * PLAYER_SPEED * elapsed;
        self.player += movement;
        self.player.x = self.player.x.clamp(PLAYER_RADIUS, WIDTH - PLAYER_RADIUS);
        self.player.y = self.player.y.clamp(PLAYER_RADIUS, HEIGHT - PLAYER_RADIUS);
    }

    fn talk(&mut self) {
        if self.scene == Scene::Exploring
            && self.player.distance(GUIDE) <= INTERACTION_DISTANCE
        {
            self.scene = Scene::Dialogue;
        }
    }

    fn confirm(&mut self) {
        match self.scene {
            Scene::Dialogue => {
                self.health = MAX_HEALTH;
                self.enemy_health = 6;
                self.scene = Scene::Battle;
            }
            Scene::Victory | Scene::Defeat => self.scene = Scene::Exploring,
            _ => {}
        }
    }

    fn attack(&mut self) {
        if self.scene != Scene::Battle {
            return;
        }

        self.enemy_health = (self.enemy_health - 2).max(0);
        if self.enemy_health == 0 {
            self.scene = Scene::Victory;
        } else {
            self.health = (self.health - 2).max(0);
            if self.health == 0 {
                self.scene = Scene::Defeat;
            }
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "RPG Prototype".to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        ..Default::default()
    }
}

fn update(game: &mut Game) {
    if game.scene == Scene::Exploring {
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
        game.move_player(direction, get_frame_time().min(0.05));
        if is_key_pressed(KeyCode::E) {
            game.talk();
        }
    }
    if is_key_pressed(KeyCode::Enter) {
        game.confirm();
    }
    if is_key_pressed(KeyCode::Space) {
        game.attack();
    }
}

fn draw_world(game: &Game) {
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::from_rgba(74, 128, 77, 255));
    draw_rectangle(70.0, 70.0, 660.0, 460.0, Color::from_rgba(99, 153, 94, 255));
    draw_circle(GUIDE.x, GUIDE.y, 18.0, GOLD);
    draw_text("Guide", GUIDE.x - 25.0, GUIDE.y - 28.0, 22.0, WHITE);
    draw_circle(game.player.x, game.player.y, PLAYER_RADIUS, SKYBLUE);
    draw_text("WASD / arrows: move", 20.0, 30.0, 24.0, WHITE);
    if game.player.distance(GUIDE) <= INTERACTION_DISTANCE && game.scene == Scene::Exploring {
        draw_text("Press E to talk", 20.0, 58.0, 24.0, WHITE);
    }
}

fn draw_panel(title: &str, message: &str, hint: &str) {
    draw_rectangle(80.0, 390.0, 640.0, 160.0, Color::from_rgba(20, 29, 38, 240));
    draw_text(title, 105.0, 430.0, 30.0, GOLD);
    draw_text(message, 105.0, 470.0, 24.0, WHITE);
    draw_text(hint, 105.0, 520.0, 22.0, LIGHTGRAY);
}

fn draw_game(game: &Game) {
    match game.scene {
        Scene::Exploring | Scene::Dialogue => {
            draw_world(game);
            if game.scene == Scene::Dialogue {
                draw_panel(
                    "Guide",
                    "A slime is blocking the path. Ready to fight?",
                    "Press Enter to begin",
                );
            }
        }
        Scene::Battle | Scene::Victory | Scene::Defeat => {
            draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::from_rgba(42, 67, 82, 255));
            draw_circle(220.0, 270.0, 32.0, SKYBLUE);
            draw_circle(580.0, 270.0, 38.0, LIME);
            draw_text(&format!("You: {} HP", game.health), 145.0, 200.0, 28.0, WHITE);
            draw_text(&format!("Slime: {} HP", game.enemy_health), 500.0, 200.0, 28.0, WHITE);
            match game.scene {
                Scene::Battle => draw_panel("Battle", "Your attack deals 2 damage.", "Press Space to attack"),
                Scene::Victory => draw_panel("Victory!", "The slime has been defeated.", "Press Enter to return"),
                Scene::Defeat => draw_panel("Defeat", "The slime won this time.", "Press Enter to return"),
                _ => {}
            }
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    loop {
        update(&mut game);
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
        draw_game(&game);
        set_default_camera();
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_is_normalized_and_stays_inside_world() {
        let mut game = Game::new();
        let start = game.player;
        game.move_player(vec2(1.0, 1.0), 1.0);
        assert!((game.player.distance(start) - PLAYER_SPEED).abs() < 0.001);
        game.move_player(vec2(-1.0, -1.0), 100.0);
        assert_eq!(game.player, vec2(PLAYER_RADIUS, PLAYER_RADIUS));
    }

    #[test]
    fn guide_can_only_be_interacted_with_nearby() {
        let mut game = Game::new();
        game.talk();
        assert!(game.scene == Scene::Exploring);
        game.player = GUIDE;
        game.talk();
        assert!(game.scene == Scene::Dialogue);
    }

    #[test]
    fn battle_can_be_won_and_restarted() {
        let mut game = Game::new();
        game.scene = Scene::Dialogue;
        game.confirm();
        game.attack();
        game.attack();
        game.attack();
        assert!(game.scene == Scene::Victory);
        assert_eq!(game.health, 6);
        game.confirm();
        game.talk();
        game.player = GUIDE;
        game.talk();
        game.confirm();
        assert_eq!(game.health, MAX_HEALTH);
        assert_eq!(game.enemy_health, 6);
        assert!(game.scene == Scene::Battle);
    }

    #[test]
    fn battle_can_be_lost() {
        let mut game = Game::new();
        game.scene = Scene::Battle;
        game.health = 2;
        game.attack();
        assert!(game.scene == Scene::Defeat);
        assert_eq!(game.health, 0);
    }
}
