use bevy::prelude::*;

use crate::grid::Grid;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum TileType {
    #[default]
    None,
    Start,
    End,
    Wall,
}
impl TileType {
    pub fn color(&self) -> Color {
        match *self {
            TileType::None => BG_COLOR,
            TileType::Wall => WALL_COLOR,
            TileType::Start => START_COLOR,
            TileType::End => END_COLOR,
        }
    }
}
pub const BG_COLOR: Color = Color::srgb(224. / 255., 251. / 255., 252. / 255.);
pub const WALL_COLOR: Color = Color::srgb(41. / 255., 50. / 255., 65. / 255.);
pub const START_COLOR: Color = Color::srgb(0.18, 0.55, 0.34);
pub const END_COLOR: Color = Color::srgb(1., 0., 0.);
pub const CLOSED_COLOR: Color = Color::srgb(152. / 255., 193. / 255., 217. / 255.);
pub const OPEN_COLOR: Color = Color::srgb(61. / 255., 90. / 255., 128. / 255.);
pub const PATH_COLOR: Color = Color::srgb(238. / 255., 108. / 255., 77. / 255.);

/// Query for the sprites of every visual tile.
pub type TileSprites<'w, 's> = Query<'w, 's, &'static mut Sprite, With<VisualTile>>;

/// Sets the color of a visual tile.
pub fn recolor_tile(sprites: &mut TileSprites, entity: Entity, color: Color) {
    match sprites.get_mut(entity) {
        Ok(mut sprite) => sprite.color = color,
        Err(error) => warn!("Could not recolor tile: {error}"),
    }
}

#[derive(Clone, Copy)]
pub struct Tile {
    pub entity: Entity,                 //Entity containing the sprite to be rendered
    pub position: (usize, usize),       //(x, y) position of the tile in the grid
    pub parent: Option<(usize, usize)>, //Optional (x, y) position of the tile's parent
    pub tile_type: TileType,
}
impl Default for Tile {
    fn default() -> Self {
        Self::new(Entity::PLACEHOLDER, (0, 0), None, TileType::default())
    }
}
impl Tile {
    pub fn new(
        entity: Entity,
        position: (usize, usize),
        parent: Option<(usize, usize)>,
        tile_type: TileType,
    ) -> Self {
        Self {
            entity,
            position,
            parent,
            tile_type,
        }
    }

    //Sets the Tile's type and sets the VisualTile's color
    pub fn set_type(&mut self, new_type: TileType, sprites: &mut TileSprites) {
        self.tile_type = new_type;
        recolor_tile(sprites, self.entity, new_type.color());
    }

    //Swap tile between wall and none if new_type is None, do not overwrite start or end
    pub fn click(&mut self, sprites: &mut TileSprites, new_type: Option<TileType>) -> TileType {
        let new_type = match self.tile_type {
            TileType::Start | TileType::End => self.tile_type,
            TileType::None => new_type.unwrap_or(TileType::Wall),
            TileType::Wall => new_type.unwrap_or(TileType::None),
        };
        self.set_type(new_type, sprites);
        new_type
    }
}

#[derive(Component)]
pub struct VisualTile {
    pub x: usize,
    pub y: usize,
}
impl VisualTile {
    /// Everything needed to draw and pick the tile at `position`.
    pub fn bundle((x, y): (usize, usize), size: f32, tile_type: TileType) -> impl Bundle {
        let spacing = size + 0.25;
        let translation = vec3(x as f32 * spacing, y as f32 * spacing, 0.) + size / 2.;
        (
            Self { x, y },
            Sprite::from_color(tile_type.color(), Vec2::splat(size)),
            Transform::from_translation(translation),
            Pickable::default(),
        )
    }
}

pub fn process_tile_click_events(
    mut presses: MessageReader<PointerPress>,
    mut hovers: MessageReader<PointerOver>,
    visual_tiles: Query<&VisualTile>,
    mut sprites: TileSprites,
    mut grid: Single<&mut Grid>,
    mut hover_tile_type: Local<TileType>,
    mouse_state: Res<ButtonInput<MouseButton>>,
) {
    let mouse_pressed = mouse_state.pressed(MouseButton::Left);
    if !mouse_pressed {
        *hover_tile_type = TileType::default()
    }

    //Presses go first so that entering and pressing a tile in one frame only toggles it once.
    //The pointer can also be over things that are not tiles, such as the window or the GUI.
    for press in presses.read() {
        if press.button != PointerButton::Primary {
            continue;
        }
        if let Ok(tile) = visual_tiles.get(press.entity) {
            *hover_tile_type = grid.grid[tile.y][tile.x].click(&mut sprites, None);
        }
    }

    for hover in hovers.read() {
        if !mouse_pressed {
            continue;
        }
        let Ok(tile) = visual_tiles.get(hover.entity) else {
            continue;
        };
        let position = (tile.x, tile.y);
        if position == grid.start || position == grid.end {
            continue;
        }
        match *hover_tile_type {
            TileType::End => grid.set_end(position, &mut sprites),
            TileType::Start => grid.set_start(position, &mut sprites),
            TileType::None | TileType::Wall => {
                grid.grid[tile.y][tile.x].click(&mut sprites, Some(*hover_tile_type));
            }
        }
    }
}
