use macroquad::prelude::*;

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 600.0;
const TILE: f32 = 40.0;
const MAZE_X: f32 = 60.0;
const MAZE_Y: f32 = 115.0;
const PLAYER_RADIUS: f32 = 12.0;
const PLAYER_SPEED: f32 = 180.0;
const TIME_LIMIT: f32 = 60.0;

const MAZE: [&str; 11] = [
    "#################",
    "#S....#....#...E#",
    "#.###.#.##.#.##.#",
    "#...#.#..a.#....#",
    "###.#.###..###..#",
    "#...#.#....#....#",
    "#.###.#.##.#.##.#",
    "#....A#...B#b...#",
    "#.##..#....#.##.#",
    "#.....#....#....#",
    "#################",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    Playing,
    Victory,
    Defeat,
}

struct Game {
    player: Vec2,
    time_left: f32,
    scene: Scene,
    portal_lock: Option<u8>,
}

fn tile_center(col: usize, row: usize) -> Vec2 {
    vec2(
        MAZE_X + (col as f32 + 0.5) * TILE,
        MAZE_Y + (row as f32 + 0.5) * TILE,
    )
}

fn find_tile(tile: u8) -> Vec2 {
    for (row, line) in MAZE.iter().enumerate() {
        if let Some(col) = line.bytes().position(|value| value == tile) {
            return tile_center(col, row);
        }
    }
    panic!("Stage is missing tile {}", tile as char);
}

fn tile_at(point: Vec2) -> u8 {
    let col = ((point.x - MAZE_X) / TILE).floor() as isize;
    let row = ((point.y - MAZE_Y) / TILE).floor() as isize;
    if row < 0 || row >= MAZE.len() as isize || col < 0 || col >= MAZE[0].len() as isize {
        return b'#';
    }
    MAZE[row as usize].as_bytes()[col as usize]
}

fn collides_with_wall(point: Vec2) -> bool {
    for (row, line) in MAZE.iter().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            if tile != b'#' {
                continue;
            }
            let left = MAZE_X + col as f32 * TILE;
            let top = MAZE_Y + row as f32 * TILE;
            let nearest = vec2(
                point.x.clamp(left, left + TILE),
                point.y.clamp(top, top + TILE),
            );
            if point.distance_squared(nearest) < PLAYER_RADIUS * PLAYER_RADIUS {
                return true;
            }
        }
    }
    tile_at(point) == b'#'
}

fn paired_portal(tile: u8) -> Option<u8> {
    match tile {
        b'A' => Some(b'a'),
        b'a' => Some(b'A'),
        b'B' => Some(b'b'),
        b'b' => Some(b'B'),
        _ => None,
    }
}

impl Game {
    fn new() -> Self {
        Self {
            player: find_tile(b'S'),
            time_left: TIME_LIMIT,
            scene: Scene::Playing,
            portal_lock: None,
        }
    }

    fn move_player(&mut self, direction: Vec2, elapsed: f32) {
        let movement = direction.normalize_or_zero() * PLAYER_SPEED * elapsed;
        // Small steps prevent crossing walls or portals during a long frame.
        let steps = (movement.length() / (PLAYER_RADIUS / 2.0)).ceil().max(1.0) as usize;
        let step = movement / steps as f32;
        for _ in 0..steps {
            let horizontal = self.player + vec2(step.x, 0.0);
            if !collides_with_wall(horizontal) {
                self.player = horizontal;
            }
            let vertical = self.player + vec2(0.0, step.y);
            if !collides_with_wall(vertical) {
                self.player = vertical;
            }

            let tile = tile_at(self.player);
            if self.portal_lock != Some(tile) {
                self.portal_lock = None;
                if let Some(destination) = paired_portal(tile) {
                    self.player = find_tile(destination);
                    self.portal_lock = Some(destination);
                }
            }
            if tile_at(self.player) == b'E' {
                self.scene = Scene::Victory;
                break;
            }
        }
    }

    fn tick(&mut self, direction: Vec2, elapsed: f32) {
        if self.scene != Scene::Playing {
            return;
        }
        self.time_left = (self.time_left - elapsed).max(0.0);
        if self.time_left == 0.0 {
            self.scene = Scene::Defeat;
        } else {
            self.move_player(direction, elapsed.min(0.05));
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Portal Labyrinth".to_owned(),
        window_width: WIDTH as i32,
        window_height: HEIGHT as i32,
        ..Default::default()
    }
}

fn update(game: &mut Game) {
    if game.scene != Scene::Playing && is_key_pressed(KeyCode::Enter) {
        *game = Game::new();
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

fn draw_world(game: &Game) {
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::from_rgba(27, 38, 42, 255));
    draw_text("PORTAL LABYRINTH", 60.0, 38.0, 30.0, GOLD);
    let timer_color = if game.time_left <= 10.0 { RED } else { WHITE };
    draw_text(
        format!("Time: {:.1}", game.time_left),
        600.0,
        38.0,
        28.0,
        timer_color,
    );
    draw_text(
        "WASD / arrows: move    Match portals to reach the exit",
        60.0,
        78.0,
        22.0,
        LIGHTGRAY,
    );

    for (row, line) in MAZE.iter().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            let x = MAZE_X + col as f32 * TILE;
            let y = MAZE_Y + row as f32 * TILE;
            let center = tile_center(col, row);
            if tile == b'#' {
                draw_rectangle(x, y, TILE, TILE, Color::from_rgba(65, 87, 89, 255));
                draw_rectangle_lines(
                    x + 1.0,
                    y + 1.0,
                    TILE - 2.0,
                    TILE - 2.0,
                    1.0,
                    Color::from_rgba(78, 101, 100, 255),
                );
            } else {
                draw_rectangle(x, y, TILE, TILE, Color::from_rgba(99, 153, 94, 255));
                match tile {
                    b'S' => {
                        draw_circle_lines(center.x, center.y, 15.0, 2.0, WHITE);
                    }
                    b'E' => {
                        draw_rectangle(x + 7.0, y + 5.0, 26.0, 30.0, GOLD);
                        draw_rectangle(
                            x + 12.0,
                            y + 10.0,
                            16.0,
                            25.0,
                            Color::from_rgba(84, 70, 38, 255),
                        );
                    }
                    b'A' | b'a' | b'B' | b'b' => {
                        let color = if tile == b'A' || tile == b'a' {
                            SKYBLUE
                        } else {
                            ORANGE
                        };
                        draw_circle(center.x, center.y, 16.0, color);
                        draw_circle(center.x, center.y, 10.0, Color::from_rgba(39, 51, 61, 255));
                        draw_circle_lines(center.x, center.y, 6.0, 2.0, color);
                    }
                    _ => {}
                }
            }
        }
    }
    draw_circle(game.player.x, game.player.y, PLAYER_RADIUS, WHITE);
    draw_circle(game.player.x, game.player.y, PLAYER_RADIUS - 3.0, SKYBLUE);

    if game.scene != Scene::Playing {
        draw_rectangle(
            150.0,
            235.0,
            500.0,
            130.0,
            Color::from_rgba(20, 29, 38, 245),
        );
        let (title, message) = if game.scene == Scene::Victory {
            ("You escaped!", "Stage 1 complete.")
        } else {
            ("Time is up!", "The labyrinth wins this round.")
        };
        draw_text(title, 180.0, 275.0, 32.0, GOLD);
        draw_text(message, 180.0, 310.0, 24.0, WHITE);
        draw_text("Press Enter to try again", 180.0, 342.0, 22.0, LIGHTGRAY);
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
        draw_world(&game);
        set_default_camera();
        next_frame().await;
    }
}

#[cfg(test)]
mod tests;
