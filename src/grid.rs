use crate::solve_buffer::SolveBuffer;
use crate::solver::SolverState;
use crate::tile::*;
use bevy::prelude::*;

pub const DEFAULT_GRID_SIZE: usize = 20;
pub const MIN_GRID_SIZE: usize = 5;
pub const MAX_GRID_SIZE: usize = 100;

#[derive(Message)]
pub enum GridEvent {
    Resize(usize),
    Clear,
    Reset,
    Solve,
}

#[derive(Default, Component)]
pub struct Grid {
    pub grid: Vec<Vec<Tile>>,
    pub start: (usize, usize),
    pub end: (usize, usize),
    visual_size: f32,
    pub grid_size: usize,
}
impl Grid {
    pub fn spawn_grid(
        commands: &mut Commands,
        grid_size: usize,
        visual_size: f32,
        translation: Vec3,
    ) {
        if grid_size < MIN_GRID_SIZE {
            return;
        }

        let start = (1, 1);
        let end = (grid_size - 2, grid_size - 2);
        let mut grid: Vec<Vec<Tile>> = vec![];
        let sprite_size = Grid::sprite_size(visual_size, grid_size);

        commands
            .spawn((
                Transform::from_translation(translation),
                Visibility::default(),
            ))
            .with_children(|builder| {
                for y in 0..grid_size {
                    let mut row: Vec<Tile> = vec![];
                    for x in 0..grid_size {
                        let tile_type = if (x, y) == start {
                            TileType::Start
                        } else if (x, y) == end {
                            TileType::End
                        } else {
                            TileType::None
                        };
                        let entity = builder
                            .spawn(VisualTile::bundle((x, y), sprite_size, tile_type))
                            .id();
                        row.push(Tile::new(entity, (x, y), None, tile_type));
                    }
                    grid.push(row);
                }
            })
            .insert(Grid {
                grid,
                start,
                end,
                visual_size,
                grid_size,
            });
    }

    pub fn resize(
        &mut self,
        entity: Entity,
        commands: &mut Commands,
        new_size: usize,
        sprites: &mut TileSprites,
    ) {
        if new_size < MIN_GRID_SIZE {
            return;
        }

        self.grid.resize(new_size, vec![Tile::default(); new_size]);
        self.grid.iter_mut().for_each(|row| {
            row.resize(new_size, Tile::default());
        });
        self.grid_size = new_size;

        //reset start and end tiles if they were deleted
        let default_start = (1, 1);
        let default_end = (new_size - 2, new_size - 2);
        if !self.contains(self.start) {
            if self.end == default_start {
                self.set_end(default_end, sprites);
            }
            self.set_start(default_start, sprites);
        }
        if !self.contains(self.end) {
            if self.start == default_end {
                self.set_start(default_start, sprites);
            }
            self.set_end(default_end, sprites);
        }

        let sprite_size = Grid::sprite_size(self.visual_size, self.grid_size);

        commands
            .entity(entity)
            .despawn_children()
            .with_children(|builder| {
                for (y, row) in self.grid.iter_mut().enumerate() {
                    for (x, tile) in row.iter_mut().enumerate() {
                        tile.entity = builder
                            .spawn(VisualTile::bundle((x, y), sprite_size, tile.tile_type))
                            .id();
                        tile.position = (x, y);
                    }
                }
            });
    }

    //reset the color of every tile except for Wall, Start, and End
    pub fn clear(&mut self, sprites: &mut TileSprites) {
        for tile in self.grid.iter_mut().flatten() {
            tile.set_type(tile.tile_type, sprites);
        }
    }

    //reset the entire grid back to its original state
    pub fn reset(&mut self, sprites: &mut TileSprites) {
        for tile in self.grid.iter_mut().flatten() {
            tile.set_type(TileType::None, sprites);
        }
        self.set_end((self.grid_size - 2, self.grid_size - 2), sprites);
        self.set_start((1, 1), sprites);
    }

    pub fn solve(&mut self, solver_state: &SolverState, solve_buffer: &mut SolveBuffer) {
        solver_state.algorithm.get_algorithm()(
            self,
            solve_buffer,
            solver_state.heuristic.get_heuristic(),
        );
    }

    fn contains(&self, (x, y): (usize, usize)) -> bool {
        x < self.grid_size && y < self.grid_size
    }

    //resets type and color of previous start and sets new start
    pub fn set_start(&mut self, new: (usize, usize), sprites: &mut TileSprites) {
        if !self.contains(new) {
            return;
        }
        if self.contains(self.start) {
            self.grid[self.start.1][self.start.0].set_type(TileType::None, sprites);
        }
        self.start = new;
        self.grid[new.1][new.0].set_type(TileType::Start, sprites);
    }
    pub fn get_start(&self) -> Tile {
        self.grid[self.start.1][self.start.0]
    }

    //resets type and color of previous end and sets new end
    pub fn set_end(&mut self, new: (usize, usize), sprites: &mut TileSprites) {
        if !self.contains(new) {
            return;
        }
        if self.contains(self.end) {
            self.grid[self.end.1][self.end.0].set_type(TileType::None, sprites);
        }
        self.end = new;
        self.grid[new.1][new.0].set_type(TileType::End, sprites);
    }

    //calculate the size of tile sprites
    pub fn sprite_size(visual_size: f32, grid_size: usize) -> f32 {
        (visual_size - (grid_size as f32 / 4.)) / (grid_size as f32)
    }
}

pub fn process_grid_events(
    mut commands: Commands,
    mut grid_events: MessageReader<GridEvent>,
    grid: Single<(Entity, &mut Grid)>,
    mut sprites: TileSprites,
    solver_state: Res<SolverState>,
    mut solve_buffer: ResMut<SolveBuffer>,
) {
    let (grid_entity, mut grid) = grid.into_inner();
    for event in grid_events.read() {
        solve_buffer.0.clear();
        match *event {
            GridEvent::Resize(size) => {
                grid.resize(grid_entity, &mut commands, size, &mut sprites);
            }
            GridEvent::Clear => grid.clear(&mut sprites),
            GridEvent::Reset => grid.reset(&mut sprites),
            GridEvent::Solve => {
                grid.clear(&mut sprites);
                grid.solve(&solver_state, &mut solve_buffer);
            }
        }
    }
}
