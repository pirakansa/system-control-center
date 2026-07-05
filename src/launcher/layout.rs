pub const LAUNCHER_TILE_WIDTH: f32 = 118.0;
pub const LAUNCHER_TILE_HEIGHT: f32 = 132.0;
pub const LAUNCHER_GRID_GAP: f32 = 18.0;
pub const LAUNCHER_ICON_SIZE: f32 = 76.0;

const MAX_LAUNCHER_GRID_COLUMNS: usize = 5;

pub fn launcher_grid_columns(available_width: f32) -> usize {
    let tile_with_gap = LAUNCHER_TILE_WIDTH + LAUNCHER_GRID_GAP;
    let columns = ((available_width + LAUNCHER_GRID_GAP) / tile_with_gap).floor() as usize;

    columns.clamp(1, MAX_LAUNCHER_GRID_COLUMNS)
}

pub fn launcher_grid_width(columns: usize) -> f32 {
    let columns = columns.clamp(1, MAX_LAUNCHER_GRID_COLUMNS) as f32;

    LAUNCHER_TILE_WIDTH * columns + LAUNCHER_GRID_GAP * (columns - 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_launcher_columns_from_available_width() {
        assert_eq!(launcher_grid_columns(80.0), 1);
        assert_eq!(launcher_grid_columns(260.0), 2);
        assert_eq!(launcher_grid_columns(800.0), 5);
    }

    #[test]
    fn calculates_launcher_grid_width_from_columns() {
        assert_eq!(launcher_grid_width(1), LAUNCHER_TILE_WIDTH);
        assert_eq!(
            launcher_grid_width(3),
            LAUNCHER_TILE_WIDTH * 3.0 + LAUNCHER_GRID_GAP * 2.0
        );
        assert_eq!(
            launcher_grid_width(12),
            LAUNCHER_TILE_WIDTH * 5.0 + LAUNCHER_GRID_GAP * 4.0
        );
    }
}
