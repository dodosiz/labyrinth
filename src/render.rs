use macroquad::prelude::*;

use crate::physics::{
    is_wall, portal_color, tile_center, with_alpha, Game, RetryReason, Scene, WARP_TIME,
};
use crate::stages::STAGES;
use crate::{CELEBRATION_DURATION, HEIGHT, MAZE_X, MAZE_Y, PLAYER_RADIUS, TILE, TIME_LIMIT, WIDTH};

pub(crate) fn draw_world(game: &Game) {
    let maze = &STAGES[game.stage];
    let t = game.clock;
    let neon = Color::from_rgba(0, 229, 255, 255);
    let bg = Color::from_rgba(5, 8, 20, 255);
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, bg);
    // Faint scrolling grid in the backdrop.
    let scroll = (t * 6.0) % 40.0;
    for i in 0..22 {
        let x = i as f32 * 40.0 - scroll;
        draw_line(x, 0.0, x, HEIGHT, 1.0, Color::from_rgba(20, 30, 70, 90));
    }
    for i in 0..16 {
        let y = i as f32 * 40.0 - scroll;
        draw_line(0.0, y, WIDTH, y, 1.0, Color::from_rgba(20, 30, 70, 90));
    }

    // HUD
    draw_text("PORTAL LABYRINTH", 62.0, 40.0, 32.0, with_alpha(neon, 0.25));
    draw_text("PORTAL LABYRINTH", 60.0, 38.0, 32.0, neon);
    draw_text(
        &format!("STAGE {}/{}", game.stage + 1, STAGES.len()),
        440.0,
        38.0,
        24.0,
        WHITE,
    );
    let urgent = game.time_left <= 10.0;
    let pulse = if urgent {
        0.6 + 0.4 * (t * 10.0).sin()
    } else {
        1.0
    };
    let timer_color = if urgent {
        Color::new(1.0, 0.2, 0.3, pulse)
    } else {
        WHITE
    };
    draw_text(
        format!("{:05.2}", game.time_left),
        650.0,
        40.0,
        32.0,
        timer_color,
    );
    let bar_w = WIDTH - 2.0 * MAZE_X;
    let frac = game.time_left / TIME_LIMIT;
    draw_rectangle(MAZE_X, 56.0, bar_w, 6.0, Color::from_rgba(20, 30, 60, 255));
    draw_rectangle(
        MAZE_X,
        56.0,
        bar_w * frac,
        6.0,
        if urgent {
            Color::new(1.0, 0.2, 0.3, 1.0)
        } else {
            neon
        },
    );
    draw_text(
        "WASD / ARROWS: MOVE    MATCH PORTAL COLORS    AVOID RED X TRAPS",
        MAZE_X,
        88.0,
        18.0,
        Color::from_rgba(120, 140, 190, 255),
    );

    let wall_fill = Color::from_rgba(12, 18, 40, 255);
    let floor_a = Color::from_rgba(8, 12, 28, 255);
    let floor_b = Color::from_rgba(10, 15, 34, 255);
    for (row, line) in maze.iter().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            let x = MAZE_X + col as f32 * TILE;
            let y = MAZE_Y + row as f32 * TILE;
            if tile == b'#' {
                draw_rectangle(x, y, TILE, TILE, wall_fill);
            } else {
                let floor = if (row + col) % 2 == 0 {
                    floor_a
                } else {
                    floor_b
                };
                draw_rectangle(x, y, TILE, TILE, floor);
                draw_rectangle_lines(x, y, TILE, TILE, 1.0, Color::from_rgba(18, 28, 60, 255));
            }
        }
    }

    // Neon wall edges drawn only where a wall borders open space, with a glow.
    let (c, r) = (|v: usize| v as isize, |v: usize| v as isize);
    for (row, line) in maze.iter().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            if tile != b'#' {
                continue;
            }
            let x = MAZE_X + col as f32 * TILE;
            let y = MAZE_Y + row as f32 * TILE;
            let (ci, ri) = (c(col), r(row));
            let edges = [
                (!is_wall(maze, ci, ri - 1), x, y, x + TILE, y),
                (!is_wall(maze, ci, ri + 1), x, y + TILE, x + TILE, y + TILE),
                (!is_wall(maze, ci - 1, ri), x, y, x, y + TILE),
                (!is_wall(maze, ci + 1, ri), x + TILE, y, x + TILE, y + TILE),
            ];
            for (open, x1, y1, x2, y2) in edges {
                if open {
                    draw_line(x1, y1, x2, y2, 7.0, with_alpha(neon, 0.06));
                    draw_line(x1, y1, x2, y2, 4.0, with_alpha(neon, 0.16));
                    draw_line(x1, y1, x2, y2, 1.5, with_alpha(neon, 0.95));
                }
            }
        }
    }

    // Start pad, exit and portals.
    for (row, line) in maze.iter().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            let p = tile_center(col, row);
            match tile {
                b'S' => {
                    draw_circle_lines(p.x, p.y, 15.0, 2.0, with_alpha(WHITE, 0.5));
                    draw_circle_lines(p.x, p.y, 9.0, 1.0, with_alpha(WHITE, 0.3));
                }
                b'E' => {
                    let beat = 0.5 + 0.5 * (t * 3.0).sin();
                    let gold = Color::from_rgba(255, 215, 80, 255);
                    draw_circle(p.x, p.y, 22.0, with_alpha(gold, 0.08 + 0.08 * beat));
                    draw_circle(p.x, p.y, 15.0, with_alpha(gold, 0.15 + 0.1 * beat));
                    draw_poly(p.x, p.y, 4, 12.0 + 2.0 * beat, t * 60.0, gold);
                    draw_poly(p.x, p.y, 4, 6.0, -t * 90.0, bg);
                }
                b'X' => {
                    let red = Color::from_rgba(255, 55, 80, 255);
                    let pulse = 0.6 + 0.4 * (t * 5.0).sin();
                    draw_circle(p.x, p.y, 19.0, with_alpha(red, 0.12 * pulse));
                    draw_poly_lines(p.x, p.y, 4, 17.0, 45.0, 2.0, red);
                    draw_line(p.x - 7.0, p.y - 7.0, p.x + 7.0, p.y + 7.0, 3.0, red);
                    draw_line(p.x + 7.0, p.y - 7.0, p.x - 7.0, p.y + 7.0, 3.0, red);
                }
                b'A' | b'a' | b'B' | b'b' | b'C' | b'c' | b'D' | b'd' => {
                    let color = portal_color(tile);
                    let beat = 0.5 + 0.5 * (t * 4.0).sin();
                    draw_circle(p.x, p.y, 20.0, with_alpha(color, 0.10 + 0.06 * beat));
                    draw_circle(p.x, p.y, 14.0, with_alpha(color, 0.18));
                    draw_circle(p.x, p.y, 9.0, bg);
                    for k in 0..3 {
                        let a = t * 3.0 + k as f32 * std::f32::consts::TAU / 3.0;
                        draw_circle(p.x + a.cos() * 15.0, p.y + a.sin() * 15.0, 2.5, color);
                    }
                    draw_circle_lines(p.x, p.y, 17.0, 1.5, with_alpha(color, 0.9));
                    draw_circle_lines(p.x, p.y, 9.0 + 3.0 * beat, 1.5, with_alpha(color, 0.7));
                    let label = (tile.to_ascii_uppercase() as char).to_string();
                    draw_text(&label, p.x - 5.0, p.y + 5.0, 16.0, WHITE);
                }
                _ => {}
            }
        }
    }

    // Trail
    for (pos, life) in &game.trail {
        let k = life / 0.35;
        draw_circle(
            pos.x,
            pos.y,
            PLAYER_RADIUS * (0.3 + 0.6 * k),
            with_alpha(neon, 0.18 * k),
        );
    }

    // Ball: shrinks into the entrance portal and grows out of the exit portal.
    if game.warp_age < WARP_TIME {
        let k = game.warp_age / WARP_TIME;
        let out = k * k * (3.0 - 2.0 * k);
        let shrink = (1.0 - k * 2.5).max(0.0);
        if shrink > 0.0 {
            draw_ball(game.warp_from, shrink, game.warp_color, t);
        }
        draw_ball(game.player, out, game.warp_color, t);
        let ring = 1.0 - k;
        draw_circle_lines(
            game.player.x,
            game.player.y,
            12.0 + 26.0 * k,
            2.0,
            with_alpha(game.warp_color, ring),
        );
    } else {
        draw_ball(game.player, 1.0, neon, t);
    }

    for p in &game.particles {
        draw_circle(p.pos.x, p.pos.y, 2.0, with_alpha(p.color, p.life / 0.6));
    }

    // Scanlines for a CRT feel.
    let mut y = 0.0;
    while y < HEIGHT {
        draw_line(0.0, y, WIDTH, y, 1.0, Color::new(0.0, 0.0, 0.0, 0.12));
        y += 3.0;
    }

    if let Some((reason, _)) = game.retry_notice {
        let message = match reason {
            RetryReason::TimeExpired => "TIME EXPIRED - STAGE RESTARTED",
            RetryReason::Hazard => "TRAP TRIGGERED - STAGE RESTARTED",
        };
        draw_rectangle(190.0, 560.0, 420.0, 32.0, Color::from_rgba(40, 10, 25, 245));
        draw_rectangle_lines(190.0, 560.0, 420.0, 32.0, 2.0, RED);
        let width = measure_text(message, None, 20, 1.0).width;
        draw_text(message, (WIDTH - width) / 2.0, 582.0, 20.0, WHITE);
    }

    if game.is_final_victory() {
        draw_celebration(t, game.celebration_age);
    } else if game.scene == Scene::Victory {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.0, 0.05, 0.6));
        draw_rectangle(150.0, 235.0, 500.0, 130.0, Color::from_rgba(8, 12, 30, 245));
        draw_rectangle_lines(150.0, 235.0, 500.0, 130.0, 6.0, with_alpha(neon, 0.2));
        draw_rectangle_lines(150.0, 235.0, 500.0, 130.0, 2.0, neon);
        draw_text("STAGE COMPLETE", 180.0, 277.0, 34.0, neon);
        draw_text("The next labyrinth awaits.", 180.0, 312.0, 24.0, WHITE);
        draw_text("Press Enter for next stage", 180.0, 344.0, 22.0, LIGHTGRAY);
    }
}

fn draw_celebration(t: f32, age: f32) {
    let cyan = portal_color(b'A');
    let pink = portal_color(b'B');
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.01, 0.02, 0.08, 0.94));
    let center = vec2(WIDTH / 2.0, HEIGHT / 2.0);
    for i in 0..48 {
        let angle = i as f32 * std::f32::consts::TAU / 48.0 + t * 0.12;
        let radius = 145.0 + ((t * 85.0 + i as f32 * 37.0) % 310.0);
        let p = center + vec2(angle.cos(), angle.sin()) * radius;
        let color = if i % 2 == 0 { cyan } else { pink };
        draw_line(
            p.x,
            p.y,
            p.x + angle.cos() * 18.0,
            p.y + angle.sin() * 18.0,
            2.0,
            with_alpha(color, 0.7),
        );
        draw_circle(p.x, p.y, 2.5, WHITE);
    }
    for i in 0..4 {
        let radius = 160.0 + ((t * 45.0 + i as f32 * 55.0) % 220.0);
        draw_circle_lines(
            center.x,
            center.y,
            radius,
            2.0,
            with_alpha(cyan, 0.5 * (1.0 - (radius - 160.0) / 220.0)),
        );
    }
    for i in 0..12 {
        let angle = t * 0.7 + i as f32 * std::f32::consts::TAU / 12.0;
        let p = center + vec2(angle.cos() * 305.0, angle.sin() * 215.0);
        draw_poly(
            p.x,
            p.y,
            4,
            8.0,
            t * 90.0 + i as f32 * 30.0,
            if i % 2 == 0 { cyan } else { pink },
        );
    }
    draw_rectangle(125.0, 225.0, 550.0, 155.0, Color::from_rgba(5, 10, 35, 245));
    draw_rectangle_lines(125.0, 225.0, 550.0, 155.0, 5.0, with_alpha(pink, 0.3));
    draw_rectangle_lines(125.0, 225.0, 550.0, 155.0, 2.0, cyan);
    draw_text("SYSTEM ESCAPED", 185.0, 275.0, 48.0, cyan);
    draw_text(
        "ALL STAGES COMPLETE // LEGEND ONLINE",
        175.0,
        314.0,
        22.0,
        WHITE,
    );
    let message = format!(
        "EXITING IN {:.0}",
        (CELEBRATION_DURATION - age).max(0.0).ceil()
    );
    let width = measure_text(&message, None, 22, 1.0).width;
    draw_text(&message, (WIDTH - width) / 2.0, 355.0, 22.0, LIGHTGRAY);
}

fn draw_ball(pos: Vec2, scale: f32, accent: Color, t: f32) {
    if scale <= 0.0 {
        return;
    }
    let r = PLAYER_RADIUS * scale;
    draw_circle(pos.x, pos.y, r * 2.2, with_alpha(accent, 0.07));
    draw_circle(pos.x, pos.y, r * 1.6, with_alpha(accent, 0.14));
    draw_circle(pos.x, pos.y, r, Color::from_rgba(20, 40, 70, 255));
    draw_circle_lines(pos.x, pos.y, r, 2.0, accent);
    draw_circle(pos.x, pos.y, r * 0.55, with_alpha(WHITE, 0.9));
    let a = t * 4.0;
    draw_circle(
        pos.x + a.cos() * r * 0.7,
        pos.y + a.sin() * r * 0.7,
        r * 0.18,
        accent,
    );
}
