//! Headless tests that drive the grid systems through a minimal app.

use bevy::{
    camera::NormalizedRenderTarget,
    ecs::system::RunSystemOnce,
    picking::{
        backend::HitData,
        events::Pointer,
        pointer::{Location, PointerId},
    },
    prelude::*,
    window::WindowRef,
};

use crate::{
    grid::*,
    solve_buffer::{process_update_buffer_system, SolveBuffer, UpdateTimer},
    solver::SolverState,
    tile::*,
};

type Position = (usize, usize);

fn test_app(grid_size: usize) -> App {
    let mut app = App::new();
    app.init_resource::<SolverState>()
        .init_resource::<SolveBuffer>()
        .init_resource::<UpdateTimer>()
        .init_resource::<Time>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<GridEvent>()
        .add_message::<PointerPress>()
        .add_message::<PointerOver>()
        .add_systems(
            Update,
            (process_grid_events, process_tile_click_events).chain(),
        );
    app.world_mut()
        .run_system_once(move |mut commands: Commands| {
            Grid::spawn_grid(&mut commands, grid_size, 900., Vec3::ZERO);
        })
        .unwrap();
    app
}

fn grid(app: &mut App) -> &Grid {
    app.world_mut()
        .query::<&Grid>()
        .single(app.world())
        .unwrap()
}

fn send(app: &mut App, event: GridEvent) {
    app.world_mut().write_message(event);
    app.update();
}

fn set_type(app: &mut App, (x, y): Position, tile_type: TileType) {
    app.world_mut()
        .run_system_once(
            move |mut grid: Single<&mut Grid>, mut sprites: TileSprites| match tile_type {
                TileType::Start => grid.set_start((x, y), &mut sprites),
                TileType::End => grid.set_end((x, y), &mut sprites),
                _ => grid.grid[y][x].set_type(tile_type, &mut sprites),
            },
        )
        .unwrap();
}

fn color(app: &mut App, (x, y): Position) -> Color {
    let entity = grid(app).grid[y][x].entity;
    app.world().get::<Sprite>(entity).unwrap().color
}

/// Asserts that the grid data and the spawned sprites agree with each other.
fn assert_consistent(app: &mut App) {
    let (size, start, end) = {
        let grid = grid(app);
        (grid.grid_size, grid.start, grid.end)
    };
    assert_ne!(start, end);
    assert_eq!(
        app.world_mut()
            .query::<&VisualTile>()
            .iter(app.world())
            .count(),
        size * size
    );
    for y in 0..size {
        for x in 0..size {
            let tile = grid(app).grid[y][x];
            assert_eq!(tile.position, (x, y));
            assert_eq!(tile.tile_type == TileType::Start, (x, y) == start);
            assert_eq!(tile.tile_type == TileType::End, (x, y) == end);
            assert_eq!(color(app, (x, y)), tile.tile_type.color());
            let visual = app.world().get::<VisualTile>(tile.entity).unwrap();
            assert_eq!((visual.x, visual.y), (x, y));
        }
    }
}

/// Tiles on the solved path, ordered from the end back to the start.
fn solved_path(app: &mut App) -> Vec<Position> {
    let path: Vec<Entity> = app
        .world()
        .resource::<SolveBuffer>()
        .0
        .iter()
        .flatten()
        .filter(|event| event.color == PATH_COLOR)
        .map(|event| event.sprite_entity)
        .collect();
    path.into_iter()
        .map(|entity| {
            let tile = app.world().get::<VisualTile>(entity).unwrap();
            (tile.x, tile.y)
        })
        .collect()
}

fn pointer(app: &mut App) -> Pointer {
    let window = app.world_mut().spawn_empty().id();
    let target = WindowRef::Entity(window).normalize(None).unwrap();
    Pointer::new(
        PointerId::Mouse,
        Location {
            target: NormalizedRenderTarget::Window(target),
            position: Vec2::ZERO,
        },
    )
}

fn write_press(app: &mut App, entity: Entity, button: PointerButton) {
    let pointer = pointer(app);
    let hit = HitData::new(entity, 0., None, None);
    app.world_mut().write_message(PointerPress {
        entity,
        pointer,
        button,
        hit,
        count: 1,
    });
}

fn write_over(app: &mut App, entity: Entity) {
    let pointer = pointer(app);
    let hit = HitData::new(entity, 0., None, None);
    app.world_mut().write_message(PointerOver {
        entity,
        pointer,
        hit,
    });
}

/// Presses the left button on the first tile and drags over the rest, one tile per frame.
fn drag(app: &mut App, tiles: &[Position]) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    for (index, &(x, y)) in tiles.iter().enumerate() {
        let entity = grid(app).grid[y][x].entity;
        write_over(app, entity);
        if index == 0 {
            write_press(app, entity, PointerButton::Primary);
        }
        app.update();
    }
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
    app.update();
}

#[test]
fn spawned_grid_is_consistent() {
    let mut app = test_app(DEFAULT_GRID_SIZE);
    assert_eq!(grid(&mut app).start, (1, 1));
    assert_eq!(grid(&mut app).end, (18, 18));
    assert_consistent(&mut app);
}

#[test]
fn resize_keeps_walls_and_endpoints_that_still_fit() {
    let mut app = test_app(10);
    set_type(&mut app, (3, 2), TileType::Wall);
    set_type(&mut app, (4, 4), TileType::End);

    for size in [7, 30, MIN_GRID_SIZE] {
        send(&mut app, GridEvent::Resize(size));
        assert_eq!(grid(&mut app).grid_size, size);
        assert_eq!(grid(&mut app).end, (4, 4));
        assert_eq!(grid(&mut app).grid[2][3].tile_type, TileType::Wall);
        assert_consistent(&mut app);
    }
}

#[test]
fn resize_below_the_minimum_is_ignored() {
    let mut app = test_app(10);
    send(&mut app, GridEvent::Resize(MIN_GRID_SIZE - 1));
    assert_eq!(grid(&mut app).grid_size, 10);
    assert_consistent(&mut app);
}

/// Regression test: the end tile used to vanish when neither endpoint fit the new grid.
#[test]
fn shrinking_past_both_endpoints_restores_both() {
    let mut app = test_app(20);
    set_type(&mut app, (17, 17), TileType::Start);

    send(&mut app, GridEvent::Resize(10));

    assert_eq!(grid(&mut app).start, (1, 1));
    assert_eq!(grid(&mut app).end, (8, 8));
    assert_consistent(&mut app);
}

#[test]
fn shrinking_does_not_stack_a_displaced_endpoint_on_the_other() {
    let mut app = test_app(20);
    set_type(&mut app, (8, 8), TileType::Start);
    send(&mut app, GridEvent::Resize(10));
    assert_eq!((grid(&mut app).start, grid(&mut app).end), ((1, 1), (8, 8)));
    assert_consistent(&mut app);

    let mut app = test_app(20);
    set_type(&mut app, (15, 15), TileType::Start);
    set_type(&mut app, (1, 1), TileType::End);
    send(&mut app, GridEvent::Resize(10));
    assert_eq!((grid(&mut app).start, grid(&mut app).end), ((1, 1), (8, 8)));
    assert_consistent(&mut app);
}

#[test]
fn reset_restores_the_original_grid() {
    let mut app = test_app(10);
    set_type(&mut app, (3, 2), TileType::Wall);
    set_type(&mut app, (5, 5), TileType::Start);
    set_type(&mut app, (1, 1), TileType::End);

    send(&mut app, GridEvent::Reset);

    assert_eq!((grid(&mut app).start, grid(&mut app).end), ((1, 1), (8, 8)));
    assert_eq!(grid(&mut app).grid[2][3].tile_type, TileType::None);
    assert_consistent(&mut app);
}

#[test]
fn solve_finds_the_diagonal_on_an_empty_grid() {
    let mut app = test_app(10);
    send(&mut app, GridEvent::Solve);
    let expected: Vec<Position> = (2..8).rev().map(|i| (i, i)).collect();
    assert_eq!(solved_path(&mut app), expected);
}

#[test]
fn solve_goes_around_walls() {
    let mut app = test_app(10);
    //leave a single gap at the top of the wall
    for y in 0..9 {
        set_type(&mut app, (5, y), TileType::Wall);
    }

    send(&mut app, GridEvent::Solve);

    let path = solved_path(&mut app);
    assert!(path.contains(&(5, 9)));
    let mut steps = vec![(8, 8)];
    steps.extend(&path);
    steps.push((1, 1));
    for pair in steps.windows(2) {
        assert!(pair[0].0.abs_diff(pair[1].0) <= 1 && pair[0].1.abs_diff(pair[1].1) <= 1);
    }
    for (x, y) in path {
        assert_eq!(grid(&mut app).grid[y][x].tile_type, TileType::None);
    }
}

#[test]
fn solve_without_a_route_finds_no_path() {
    let mut app = test_app(10);
    for y in 0..10 {
        set_type(&mut app, (5, y), TileType::Wall);
    }
    send(&mut app, GridEvent::Solve);
    assert!(solved_path(&mut app).is_empty());
    assert!(!app.world().resource::<SolveBuffer>().0.is_empty());
}

#[test]
fn solution_is_drawn_over_time_and_cleared() {
    let mut app = test_app(10);
    app.add_systems(Update, process_update_buffer_system);
    send(&mut app, GridEvent::Solve);

    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(1));
    app.update();
    assert!(app.world().resource::<SolveBuffer>().0.is_empty());
    assert_eq!(color(&mut app, (4, 4)), PATH_COLOR);

    send(&mut app, GridEvent::Clear);
    assert_consistent(&mut app);
}

#[test]
fn dragging_draws_and_erases_walls() {
    let mut app = test_app(10);
    let tiles = [(3, 3), (4, 3), (5, 3)];

    drag(&mut app, &tiles);
    for (x, y) in tiles {
        assert_eq!(grid(&mut app).grid[y][x].tile_type, TileType::Wall);
    }
    assert_consistent(&mut app);

    drag(&mut app, &tiles[..2]);
    assert_eq!(grid(&mut app).grid[3][3].tile_type, TileType::None);
    assert_eq!(grid(&mut app).grid[3][4].tile_type, TileType::None);
    assert_eq!(grid(&mut app).grid[3][5].tile_type, TileType::Wall);
    assert_consistent(&mut app);
}

#[test]
fn dragging_moves_endpoints_but_not_onto_each_other() {
    let mut app = test_app(10);
    drag(&mut app, &[(1, 1), (2, 2), (3, 3)]);
    assert_eq!(grid(&mut app).start, (3, 3));
    assert_consistent(&mut app);

    drag(&mut app, &[(8, 8), (4, 4), (3, 3)]);
    assert_eq!((grid(&mut app).start, grid(&mut app).end), ((3, 3), (4, 4)));
    assert_consistent(&mut app);
}

#[test]
fn unrelated_pointer_input_is_ignored() {
    let mut app = test_app(10);
    let tile = grid(&mut app).grid[3][3].entity;
    let not_a_tile = app.world_mut().spawn_empty().id();

    write_press(&mut app, tile, PointerButton::Secondary);
    write_press(&mut app, not_a_tile, PointerButton::Primary);
    write_over(&mut app, tile);
    app.update();

    assert_eq!(grid(&mut app).grid[3][3].tile_type, TileType::None);
    assert_consistent(&mut app);
}
