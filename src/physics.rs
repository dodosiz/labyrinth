use macroquad::prelude::*;

use crate::sound::SoundCue;
use crate::stages::STAGES;
use crate::{CELEBRATION_DURATION, MAZE_X, MAZE_Y, PLAYER_RADIUS, PLAYER_SPEED, TILE, TIME_LIMIT};

const ACCEL: f32 = 22.0;
pub(crate) const WARP_TIME: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scene {
    Playing,
    Victory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RetryReason {
    TimeExpired,
    Hazard,
}

pub(crate) struct Particle {
    pub(super) pos: Vec2,
    pub(super) vel: Vec2,
    pub(super) life: f32,
    pub(super) color: Color,
}

pub(crate) struct Game {
    pub(super) stage: usize,
    pub(super) player: Vec2,
    pub(super) velocity: Vec2,
    pub(super) time_left: f32,
    pub(super) scene: Scene,
    pub(super) portal_lock: Option<u8>,
    pub(super) clock: f32,
    pub(super) celebration_age: f32,
    pub(super) warp_age: f32,
    pub(super) warp_from: Vec2,
    pub(super) warp_color: Color,
    pub(super) trail: Vec<(Vec2, f32)>,
    pub(super) particles: Vec<Particle>,
    pub(super) retry_notice: Option<(RetryReason, f32)>,
    sound_cues: Vec<SoundCue>,
}

pub(crate) fn portal_color(tile: u8) -> Color {
    match tile.to_ascii_uppercase() {
        b'A' => Color::from_rgba(0, 229, 255, 255),
        b'B' => Color::from_rgba(255, 64, 200, 255),
        b'C' => Color::from_rgba(80, 255, 130, 255),
        b'D' => Color::from_rgba(255, 160, 40, 255),
        _ => unreachable!("not a portal"),
    }
}

pub(crate) fn with_alpha(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, alpha.clamp(0.0, 1.0))
}

pub(crate) fn is_wall(maze: &[&str], col: isize, row: isize) -> bool {
    if row < 0 || row >= maze.len() as isize || col < 0 || col >= maze[0].len() as isize {
        return true;
    }
    maze[row as usize].as_bytes()[col as usize] == b'#'
}

pub(crate) fn tile_center(col: usize, row: usize) -> Vec2 {
    vec2(
        MAZE_X + (col as f32 + 0.5) * TILE,
        MAZE_Y + (row as f32 + 0.5) * TILE,
    )
}

pub(crate) fn find_tile(maze: &[&str], tile: u8) -> Vec2 {
    for (row, line) in maze.iter().enumerate() {
        if let Some(col) = line.bytes().position(|value| value == tile) {
            return tile_center(col, row);
        }
    }
    panic!("Stage is missing tile {}", tile as char);
}

pub(crate) fn tile_at(maze: &[&str], point: Vec2) -> u8 {
    let col = ((point.x - MAZE_X) / TILE).floor() as isize;
    let row = ((point.y - MAZE_Y) / TILE).floor() as isize;
    if row < 0 || row >= maze.len() as isize || col < 0 || col >= maze[0].len() as isize {
        return b'#';
    }
    maze[row as usize].as_bytes()[col as usize]
}

pub(crate) fn collides_with_wall(maze: &[&str], point: Vec2) -> bool {
    for (row, line) in maze.iter().enumerate() {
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
    tile_at(maze, point) == b'#'
}

pub(crate) fn paired_portal(tile: u8) -> Option<u8> {
    match tile {
        b'A' => Some(b'a'),
        b'a' => Some(b'A'),
        b'B' => Some(b'b'),
        b'b' => Some(b'B'),
        b'C' => Some(b'c'),
        b'c' => Some(b'C'),
        b'D' => Some(b'd'),
        b'd' => Some(b'D'),
        _ => None,
    }
}

impl Game {
    pub(crate) fn new() -> Self {
        Self::for_stage(0)
    }

    pub(crate) fn for_stage(stage: usize) -> Self {
        Self {
            stage,
            player: find_tile(&STAGES[stage], b'S'),
            velocity: Vec2::ZERO,
            time_left: TIME_LIMIT,
            scene: Scene::Playing,
            portal_lock: None,
            clock: 0.0,
            celebration_age: 0.0,
            warp_age: WARP_TIME,
            warp_from: Vec2::ZERO,
            warp_color: WHITE,
            trail: Vec::new(),
            particles: Vec::new(),
            retry_notice: None,
            sound_cues: Vec::new(),
        }
    }

    pub(crate) fn continue_after_end(&mut self) {
        let stage = match self.scene {
            Scene::Playing => return,
            Scene::Victory if self.stage + 1 < STAGES.len() => self.stage + 1,
            Scene::Victory => return,
        };
        *self = Self::for_stage(stage);
        self.sound_cues.push(SoundCue::StageStart);
    }

    pub(crate) fn is_final_victory(&self) -> bool {
        self.scene == Scene::Victory && self.stage + 1 == STAGES.len()
    }

    pub(crate) fn should_exit(&self) -> bool {
        self.is_final_victory() && self.celebration_age >= CELEBRATION_DURATION
    }

    fn retry(&mut self, reason: RetryReason) {
        *self = Self::for_stage(self.stage);
        self.retry_notice = Some((reason, 4.0));
        self.sound_cues.push(SoundCue::Hazard);
    }

    fn burst(&mut self, at: Vec2, color: Color) {
        for i in 0..24 {
            let angle = i as f32 / 24.0 * std::f32::consts::TAU;
            let speed = 60.0 + (i % 3) as f32 * 45.0;
            self.particles.push(Particle {
                pos: at,
                vel: vec2(angle.cos(), angle.sin()) * speed,
                life: 0.6,
                color,
            });
        }
    }

    pub(crate) fn move_player(&mut self, direction: Vec2, elapsed: f32) {
        let maze = &STAGES[self.stage];
        let target = direction.normalize_or_zero() * PLAYER_SPEED;
        let old_velocity = self.velocity;
        self.velocity += (target - self.velocity) * (1.0 - (-ACCEL * elapsed).exp());
        let movement = (old_velocity + self.velocity) * 0.5 * elapsed;
        let steps = (movement.length() / (PLAYER_RADIUS / 2.0)).ceil().max(1.0) as usize;
        let step = movement / steps as f32;
        for _ in 0..steps {
            let horizontal = self.player + vec2(step.x, 0.0);
            if !collides_with_wall(maze, horizontal) {
                self.player = horizontal;
            } else {
                self.velocity.x = 0.0;
            }
            let vertical = self.player + vec2(0.0, step.y);
            if !collides_with_wall(maze, vertical) {
                self.player = vertical;
            } else {
                self.velocity.y = 0.0;
            }

            let tile = tile_at(maze, self.player);
            if self.portal_lock != Some(tile) {
                self.portal_lock = None;
                if let Some(destination) = paired_portal(tile) {
                    let from = self.player;
                    self.player = find_tile(maze, destination);
                    self.portal_lock = Some(destination);
                    self.warp_age = 0.0;
                    self.warp_from = from;
                    self.warp_color = portal_color(tile);
                    self.burst(find_tile(maze, tile), self.warp_color);
                    self.burst(self.player, self.warp_color);
                    self.trail.clear();
                    self.sound_cues.push(SoundCue::Portal);
                }
            }
            match tile_at(maze, self.player) {
                b'E' => {
                    self.scene = Scene::Victory;
                    self.sound_cues.push(SoundCue::Victory);
                    break;
                }
                b'X' => {
                    self.retry(RetryReason::Hazard);
                    break;
                }
                _ => {}
            }
        }
    }

    fn animate(&mut self, elapsed: f32) {
        self.clock += elapsed;
        self.warp_age += elapsed;
        for (_, life) in self.trail.iter_mut() {
            *life -= elapsed;
        }
        self.trail.retain(|(_, life)| *life > 0.0);
        if self.velocity.length() > 20.0 {
            self.trail.push((self.player, 0.35));
        }
        for p in self.particles.iter_mut() {
            p.pos += p.vel * elapsed;
            p.vel *= 1.0 - (4.0 * elapsed).min(1.0);
            p.life -= elapsed;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    pub(crate) fn tick(&mut self, direction: Vec2, elapsed: f32) {
        self.animate(elapsed.min(0.05));
        if let Some((_, remaining)) = &mut self.retry_notice {
            *remaining -= elapsed;
            if *remaining <= 0.0 {
                self.retry_notice = None;
            }
        }
        if self.scene != Scene::Playing {
            if self.is_final_victory() {
                self.celebration_age += elapsed;
            }
            self.velocity *= 1.0 - (6.0 * elapsed).min(1.0);
            return;
        }
        self.time_left = (self.time_left - elapsed).max(0.0);
        if self.time_left == 0.0 {
            self.retry(RetryReason::TimeExpired);
        } else {
            self.move_player(direction, elapsed.min(0.05));
        }
    }

    pub(crate) fn take_sound_cues(&mut self) -> Vec<SoundCue> {
        self.sound_cues.drain(..).collect()
    }
}
