use super::*;

#[test]
fn walls_block_large_moves_and_allow_sliding() {
    let mut game = Game::new();
    game.move_player(vec2(-1.0, 0.0), 10.0);
    assert!(game.player.x >= MAZE_X + TILE + PLAYER_RADIUS);
    game.player = tile_center(1, 2);
    game.move_player(vec2(1.0, 1.0), 0.1);
    assert!(game.player.x < MAZE_X + 2.0 * TILE);
    assert!(game.player.y > tile_center(1, 2).y);
    assert!(!collides_with_wall(&MAZE, game.player));
}

#[test]
fn portals_work_both_ways_without_bouncing() {
    for (entrance, destination) in [(b'A', b'a'), (b'a', b'A'), (b'B', b'b'), (b'b', b'B')] {
        let mut game = Game::new();
        game.player = find_tile(&MAZE, entrance);
        game.move_player(Vec2::ZERO, 0.0);
        assert_eq!(game.player, find_tile(&MAZE, destination));
        game.move_player(Vec2::ZERO, 1.0);
        assert_eq!(game.player, find_tile(&MAZE, destination));
        assert_eq!(game.portal_lock, Some(destination));
    }
}

#[test]
fn portal_reactivates_after_leaving_and_returning() {
    let mut game = Game::new();
    game.player = find_tile(&MAZE, b'A');
    game.move_player(Vec2::ZERO, 0.0);
    game.move_player(vec2(1.0, 0.0), 0.25);
    assert_eq!(game.portal_lock, None);
    game.velocity = Vec2::ZERO;
    game.move_player(vec2(-1.0, 0.0), 0.1);
    assert_eq!(tile_at(&MAZE, game.player), b'A');
    assert_eq!(game.portal_lock, Some(b'A'));
}

#[test]
fn stage_can_be_completed_through_both_portals_before_timeout() {
    fn travel_to(game: &mut Game, col: usize, row: usize, portal: Option<u8>) {
        let target = tile_center(col, row);
        for _ in 0..500 {
            if game.scene != Scene::Playing || game.portal_lock == portal && portal.is_some() {
                return;
            }
            let delta = target - game.player;
            if delta.length() < 4.0 {
                game.velocity = Vec2::ZERO;
                return;
            }
            game.tick(delta, (delta.length() / PLAYER_SPEED).min(0.02));
        }
        panic!("Could not reach tile ({col}, {row})");
    }

    let mut game = Game::new();
    travel_to(&mut game, 5, 1, None);
    travel_to(&mut game, 5, 6, None);
    travel_to(&mut game, 5, 7, Some(b'a'));
    assert_eq!(game.portal_lock, Some(b'a'));
    travel_to(&mut game, 10, 3, None);
    travel_to(&mut game, 10, 6, None);
    travel_to(&mut game, 10, 7, Some(b'b'));
    assert_eq!(game.portal_lock, Some(b'b'));
    travel_to(&mut game, 12, 5, None);
    travel_to(&mut game, 15, 5, None);
    travel_to(&mut game, 15, 1, None);
    assert_eq!(game.scene, Scene::Victory);
    assert!(game.time_left > 0.0);
}

#[test]
fn timer_defeat_victory_and_restart() {
    let mut game = Game::new();
    game.tick(Vec2::ZERO, TIME_LIMIT);
    assert_eq!(game.scene, Scene::Defeat);
    assert_eq!(game.time_left, 0.0);
    game.player = find_tile(&MAZE, b'E');
    game.tick(Vec2::ZERO, 1.0);
    assert_eq!(game.scene, Scene::Defeat);

    game = Game::new();
    game.player = find_tile(&MAZE, b'E');
    game.tick(Vec2::ZERO, 0.1);
    assert_eq!(game.scene, Scene::Victory);
    let remaining = game.time_left;
    game.tick(Vec2::ZERO, 100.0);
    assert_eq!(game.time_left, remaining);
    game = Game::new();
    assert_eq!(game.player, find_tile(&MAZE, b'S'));
    assert_eq!(game.time_left, TIME_LIMIT);
    assert_eq!(game.scene, Scene::Playing);
}

#[test]
fn stages_have_valid_layouts_and_increasing_playable_routes() {
    use std::collections::{HashSet, VecDeque};

    let mut previous_length = 0;
    for (stage, maze) in STAGES.iter().enumerate() {
        assert!(maze.iter().all(|row| row.len() == 17));
        assert!(maze[0].bytes().all(|tile| tile == b'#'));
        assert!(maze[10].bytes().all(|tile| tile == b'#'));
        assert!(maze.iter().all(|row| row.starts_with('#') && row.ends_with('#')));
        for tile in b"SEAaBb" {
            assert_eq!(maze.iter().flat_map(|row| row.bytes()).filter(|value| value == tile).count(), 1);
        }
        assert!(maze.iter().flat_map(|row| row.bytes()).all(|tile| b"#.SEAaBb".contains(&tile)));

        let position = |tile| {
            maze.iter().enumerate().find_map(|(row, line)| {
                line.bytes().position(|value| value == tile).map(|col| (col, row))
            }).unwrap()
        };
        let start = position(b'S');
        let mut queue = VecDeque::from([(start, Vec::new())]);
        let mut seen = HashSet::from([start]);
        let route = loop {
            let ((col, row), route) = queue.pop_front().expect("stage must be solvable");
            if (col, row) == position(b'E') {
                break route;
            }
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let next = ((col as isize + dx) as usize, (row as isize + dy) as usize);
                let tile = maze[next.1].as_bytes()[next.0];
                if tile == b'#' {
                    continue;
                }
                let destination = paired_portal(tile);
                let arrival = destination.map(&position).unwrap_or(next);
                if seen.insert(arrival) {
                    let mut next_route = route.clone();
                    next_route.push((next, destination));
                    queue.push_back((arrival, next_route));
                }
            }
        };
        assert!(route.len() > previous_length, "stage {} is not longer than its predecessor", stage + 1);
        previous_length = route.len();
        assert!(route.iter().filter(|(_, portal)| portal.is_some()).count() >= 2);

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
fn stage_progression_retry_and_final_restart_reset_state() {
    let mut game = Game::for_stage(4);
    game.scene = Scene::Defeat;
    game.time_left = 0.0;
    game.portal_lock = Some(b'a');
    game.continue_after_end();
    assert_eq!(game.stage, 4);
    assert_eq!(game.player, find_tile(&STAGES[4], b'S'));
    assert_eq!(game.time_left, TIME_LIMIT);
    assert_eq!(game.portal_lock, None);
    assert_eq!(game.scene, Scene::Playing);

    game.scene = Scene::Victory;
    game.continue_after_end();
    assert_eq!(game.stage, 5);
    assert_eq!(game.player, find_tile(&STAGES[5], b'S'));
    assert_eq!(game.time_left, TIME_LIMIT);
    assert_eq!(game.scene, Scene::Playing);

    game = Game::for_stage(STAGES.len() - 1);
    game.scene = Scene::Victory;
    game.continue_after_end();
    assert_eq!(game.stage, 0);
    assert_eq!(game.player, find_tile(&STAGES[0], b'S'));
    assert_eq!(game.scene, Scene::Playing);
}
