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
    assert!(!collides_with_wall(game.player));
}

#[test]
fn portals_work_both_ways_without_bouncing() {
    for (entrance, destination) in [(b'A', b'a'), (b'a', b'A'), (b'B', b'b'), (b'b', b'B')] {
        let mut game = Game::new();
        game.player = find_tile(entrance);
        game.move_player(Vec2::ZERO, 0.0);
        assert_eq!(game.player, find_tile(destination));
        game.move_player(Vec2::ZERO, 1.0);
        assert_eq!(game.player, find_tile(destination));
        assert_eq!(game.portal_lock, Some(destination));
    }
}

#[test]
fn portal_reactivates_after_leaving_and_returning() {
    let mut game = Game::new();
    game.player = find_tile(b'A');
    game.move_player(Vec2::ZERO, 0.0);
    game.move_player(vec2(1.0, 0.0), 0.25);
    assert_eq!(game.portal_lock, None);
    game.velocity = Vec2::ZERO;
    game.move_player(vec2(-1.0, 0.0), 0.1);
    assert_eq!(tile_at(game.player), b'A');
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
    game.player = find_tile(b'E');
    game.tick(Vec2::ZERO, 1.0);
    assert_eq!(game.scene, Scene::Defeat);

    game = Game::new();
    game.player = find_tile(b'E');
    game.tick(Vec2::ZERO, 0.1);
    assert_eq!(game.scene, Scene::Victory);
    let remaining = game.time_left;
    game.tick(Vec2::ZERO, 100.0);
    assert_eq!(game.time_left, remaining);
    game = Game::new();
    assert_eq!(game.player, find_tile(b'S'));
    assert_eq!(game.time_left, TIME_LIMIT);
    assert_eq!(game.scene, Scene::Playing);
}
