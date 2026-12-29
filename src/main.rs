#![forbid(unsafe_code)]

//Dragging start/end over end/start deletes one

use bevy::prelude::*;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};
use grid::*;
use gui::*;
use solve_buffer::{process_update_buffer_system, SolveBuffer, UpdateTimer};
use solver::SolverState;
use tile::*;

mod grid;
mod gui;
mod solve_buffer;
mod solver;
#[cfg(test)]
mod tests;
mod tile;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Pathfinding".to_string(),
                resolution: (1309, 900).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .insert_resource(ClearColor(Color::srgb(0.5, 0.5, 0.5)))
        .init_resource::<SolverState>()
        .init_resource::<SolveBuffer>()
        .init_resource::<UpdateTimer>()
        .add_message::<GridEvent>()
        .add_systems(Startup, init)
        .add_systems(EguiPrimaryContextPass, gui)
        .add_systems(
            Update,
            (
                process_grid_events,
                process_tile_click_events,
                process_update_buffer_system,
            )
                .chain(),
        )
        .run();
}

fn init(mut commands: Commands, window: Single<&Window>) {
    commands.spawn(Camera2d);

    //create the grid state and visual tiles
    let bottom_left = vec3(-window.width() / 2., -window.height() / 2., 0.);
    Grid::spawn_grid(
        &mut commands,
        DEFAULT_GRID_SIZE,
        window.height(),
        bottom_left,
    );
}
