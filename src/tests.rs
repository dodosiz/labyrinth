use super::*;
use std::collections::{HashSet, VecDeque};

#[test]
fn walls_block_large_moves_and_allow_sliding() {
    let mut game = Game::new();
    game.move_player(vec2(-1.0, 0.0), 10.0);
    assert!(game.player.x >= MAZE_X + TILE + PLAYER_RADIUS);

    game = Game::for_stage(2);
    game.move_player(vec2(1.0, 1.0), 0.1);
    assert!(game.player.x > tile_center(1, 1).x);
    assert!(game.player.y < MAZE_Y + 2.0 * TILE);
    assert!(!collides_with_wall(&STAGES[2], game.player));
}

#[test]
fn portals_work_both_ways_without_bouncing() {
    for (stage, entrance, destination) in [
        (2, b'A', b'a'), (2, b'a', b'A'),
        (2, b'B', b'b'), (2, b'b', b'B'),
        (3, b'C', b'c'), (3, b'c', b'C'),
        (6, b'D', b'd'), (6, b'd', b'D'),
    ] {
        let mut game = Game::for_stage(stage);
        game.player = find_tile(&STAGES[stage], entrance);
        game.move_player(Vec2::ZERO, 0.0);
        assert_eq!(game.player, find_tile(&STAGES[stage], destination));
        game.move_player(Vec2::ZERO, 1.0);
        assert_eq!(game.player, find_tile(&STAGES[stage], destination));
        assert_eq!(game.portal_lock, Some(destination));
    }
}

#[test]
fn portal_reactivates_after_leaving_and_returning() {
    let mut game = Game::for_stage(1);
    game.player = find_tile(&STAGES[1], b'A');
    game.move_player(Vec2::ZERO, 0.0);
    game.move_player(vec2(1.0, 0.0), 0.25);
    assert_eq!(game.portal_lock, None);
    game.velocity = Vec2::ZERO;
    game.move_player(vec2(-1.0, 0.0), 0.1);
    assert_eq!(tile_at(&STAGES[1], game.player), b'A');
    assert_eq!(game.portal_lock, Some(b'A'));
}

#[test]
fn timeout_and_traps_restart_the_current_stage_with_a_notice() {
    let mut game = Game::for_stage(4);
    game.player = find_tile(&STAGES[4], b'A');
    game.portal_lock = Some(b'a');
    game.tick(Vec2::ZERO, TIME_LIMIT);
    assert_eq!(game.stage, 4);
    assert_eq!(game.player, find_tile(&STAGES[4], b'S'));
    assert_eq!(game.time_left, TIME_LIMIT);
    assert_eq!(game.portal_lock, None);
    assert_eq!(game.scene, Scene::Playing);
    assert_eq!(game.retry_notice, Some((RetryReason::TimeExpired, 4.0)));

    game.tick(Vec2::ZERO, 4.0);
    assert_eq!(game.retry_notice, None);
    game.player = find_tile(&STAGES[4], b'X');
    game.move_player(Vec2::ZERO, 0.0);
    assert_eq!(game.stage, 4);
    assert_eq!(game.player, find_tile(&STAGES[4], b'S'));
    assert_eq!(game.time_left, TIME_LIMIT);
    assert_eq!(game.retry_notice, Some((RetryReason::Hazard, 4.0)));
}

#[test]
fn stages_have_valid_layouts_risky_branches_and_playable_routes() {
    let mut previous_length = 0;
    for (stage, maze) in STAGES.iter().enumerate() {
        assert!(maze.iter().all(|row| row.len() == 17));
        assert!(maze[0].bytes().all(|tile| tile == b'#'));
        assert!(maze[10].bytes().all(|tile| tile == b'#'));
        assert!(maze.iter().all(|row| row.starts_with('#') && row.ends_with('#')));
        for tile in b"SE" {
            assert_eq!(maze.iter().flat_map(|row| row.bytes()).filter(|value| value == tile).count(), 1);
        }
        assert!(maze.iter().flat_map(|row| row.bytes()).all(|tile| b"#.SEAaBbCcDdX".contains(&tile)));
        for (upper, lower) in [(b'A', b'a'), (b'B', b'b'), (b'C', b'c'), (b'D', b'd')] {
            let count = |tile| maze.iter().flat_map(|row| row.bytes()).filter(|value| *value == tile).count();
            assert_eq!(count(upper), count(lower), "stage {} portal pair", stage + 1);
            assert!(count(upper) <= 1);
        }

        let position = |tile| {
            maze.iter().enumerate().find_map(|(row, line)| {
                line.bytes().position(|value| value == tile).map(|col| (col, row))
            }).unwrap()
        };
        let start = position(b'S');
        let mut queue = VecDeque::from([(start, Vec::new())]);
        let mut seen = HashSet::from([start]);
        let mut hazards = HashSet::new();
        let mut reachable_portals = HashSet::new();
        let mut solution = None;
        while let Some(((col, row), route)) = queue.pop_front() {
            if (col, row) == position(b'E') && solution.is_none() {
                solution = Some(route.clone());
            }
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let next = ((col as isize + dx) as usize, (row as isize + dy) as usize);
                let tile = maze[next.1].as_bytes()[next.0];
                if tile == b'#' {
                    continue;
                }
                if tile == b'X' {
                    hazards.insert(next);
                    continue;
                }
                let destination = paired_portal(tile);
                if destination.is_some() {
                    reachable_portals.insert(tile.to_ascii_uppercase());
                }
                let arrival = destination.map(&position).unwrap_or(next);
                if seen.insert(arrival) {
                    let mut next_route = route.clone();
                    next_route.push((next, destination));
                    queue.push_back((arrival, next_route));
                }
            }
        }
        let route = solution.expect("stage must be solvable without touching a trap");
        assert!(route.len() > previous_length, "stage {} is not longer than its predecessor", stage + 1);
        previous_length = route.len();
        if stage == 0 {
            assert!(route.iter().all(|(_, portal)| portal.is_none()));
        } else {
            assert!(route.iter().any(|(_, portal)| portal.is_some()));
        }
        if stage >= 3 {
            assert!(hazards.len() >= 2, "stage {} needs reachable failure paths", stage + 1);
            assert!(reachable_portals.len() >= 3, "stage {} needs varied portals", stage + 1);
        }
        if stage >= 6 {
            assert!(reachable_portals.len() >= 4, "stage {} needs four portal colors", stage + 1);
        }
        if stage == STAGES.len() - 1 {
            let portals: Vec<_> = route.iter().filter_map(|(_, portal)| *portal).collect();
            assert!(portals.len() >= 8, "the final route should require repeated portal choices");
            assert_eq!(portals.iter().map(|tile| tile.to_ascii_uppercase()).collect::<HashSet<_>>().len(), 4);
        }

        let mut game = Game::for_stage(stage);
        for ((col, row), portal) in route {
            let target = tile_center(col, row);
            for _ in 0..500 {
                if game.scene != Scene::Playing || portal.is_some() && game.portal_lock == portal {
                    break;
                }
                let delta = target - game.player;
                if portal.is_none() && delta.length() < 4.0 {
                    break;
                }
                game.tick(delta, 0.01);
            }
            if let Some(destination) = portal {
                assert_eq!(game.portal_lock, Some(destination), "stage {} portal", stage + 1);
            } else if game.scene == Scene::Playing {
                assert!(game.player.distance(target) < 4.0, "stage {} tile ({col}, {row})", stage + 1);
            }
            game.velocity = Vec2::ZERO;
        }
        assert_eq!(game.scene, Scene::Victory, "stage {}", stage + 1);
        assert!(game.time_left > 0.0);
    }
}

#[test]
fn stage_progression_and_final_celebration_exit() {
    let mut game = Game::for_stage(4);
    game.player = find_tile(&STAGES[4], b'E');
    game.tick(Vec2::ZERO, 0.1);
    assert_eq!(game.scene, Scene::Victory);
    let remaining = game.time_left;
    game.tick(Vec2::ZERO, 100.0);
    assert_eq!(game.time_left, remaining);
    assert!(!game.should_exit());
    game.continue_after_end();
    assert_eq!(game.stage, 5);
    assert_eq!(game.player, find_tile(&STAGES[5], b'S'));
    assert_eq!(game.time_left, TIME_LIMIT);
    assert_eq!(game.scene, Scene::Playing);

    game = Game::for_stage(STAGES.len() - 1);
    game.player = find_tile(&STAGES[game.stage], b'E');
    game.tick(Vec2::ZERO, 0.1);
    assert!(game.is_final_victory());
    assert!(!game.should_exit());
    game.continue_after_end();
    assert!(game.is_final_victory());
    game.tick(Vec2::ZERO, CELEBRATION_DURATION - 1.0);
    assert!(!game.should_exit());
    game.tick(Vec2::ZERO, 1.0);
    assert!(game.should_exit());
}
