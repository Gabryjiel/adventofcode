pub const ORTHO: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
pub const DIAGONALS: [(isize, isize); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
pub const ALL: [(isize, isize); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>, // row-major: cells[y * width + x]
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, fill: T) -> Self
    where
        T: Clone,
    {
        Self {
            width,
            height,
            cells: vec![fill; width * height],
        }
    }

    pub fn from_rows(rows: Vec<Vec<T>>) -> Self {
        let height = rows.len();
        let width = rows.first().map_or(0, Vec::len);

        assert!(
            rows.iter().all(|row| row.len() == width),
            "from_rows: ragged grid, expected {width} cells per row"
        );

        Self {
            width,
            height,
            cells: rows.into_iter().flatten().collect(),
        }
    }

    pub fn from_fn(width: usize, height: usize, mut f: impl FnMut(usize, usize) -> T) -> Self {
        let mut cells = Vec::with_capacity(width * height);

        for y in 0..height {
            for x in 0..width {
                cells.push(f(x, y));
            }
        }
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn in_bounds(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    fn index(&self, x: usize, y: usize) -> Option<usize> {
        self.in_bounds(x, y).then(|| y * self.width + x)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        self.cells.get(self.index(x, y)?)
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        let index = self.index(x, y)?;
        self.cells.get_mut(index)
    }

    pub fn get_signed(&self, x: isize, y: isize) -> Option<&T> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        self.get(x, y)
    }

    pub fn set(&mut self, x: usize, y: usize, element: T) {
        let index = self.index(x, y).unwrap_or_else(|| {
            panic!(
                "({x}, {y}) out of bounds for {}x{} grid",
                self.width, self.height
            )
        });

        self.cells[index] = element;
    }

    fn neighbors(
        &self,
        x: usize,
        y: usize,
        deltas: &[(isize, isize)],
    ) -> impl Iterator<Item = (usize, usize, &T)> {
        let (sx, sy) = (x as isize, y as isize);

        deltas.iter().filter_map(move |&(dx, dy)| {
            let (nx, ny) = (sx + dx, sy + dy);
            self.get_signed(nx, ny)
                .map(|value| (nx as usize, ny as usize, value))
        })
    }

    pub fn neighbors4(&self, x: usize, y: usize) -> impl Iterator<Item = (usize, usize, &T)> + '_ {
        self.neighbors(x, y, &ORTHO)
    }

    pub fn neighbors_diagonal(
        &self,
        x: usize,
        y: usize,
    ) -> impl Iterator<Item = (usize, usize, &T)> + '_ {
        self.neighbors(x, y, &DIAGONALS)
    }

    pub fn neighbors8(&self, x: usize, y: usize) -> impl Iterator<Item = (usize, usize, &T)> + '_ {
        self.neighbors(x, y, &ALL)
    }

    pub fn positions(&self) -> impl Iterator<Item = (usize, usize)> {
        self.cells
            .iter()
            .enumerate()
            .map(|(index, _)| (index % self.width, index / self.width))
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, usize, &T)> {
        self.cells
            .iter()
            .enumerate()
            .map(|(index, element)| (index % self.width, index / self.width, element))
    }

    pub fn find(&self, pred: impl Fn(&T) -> bool) -> Option<(usize, usize)> {
        self.iter()
            .find(|(_, _, e)| pred(e))
            .map(|(x, y, _)| (x, y))
    }

    pub fn find_all(&self, predicate: impl Fn(&T) -> bool) -> Vec<(usize, usize)> {
        self.iter()
            .filter(|&(_, _, e)| predicate(e))
            .map(|(x, y, _)| (x, y))
            .collect()
    }

    pub fn map<U>(&self, mut f: impl FnMut(usize, usize, &T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.iter().map(|(x, y, e)| f(x, y, e)).collect(),
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.cells.chunks(self.width.max(1))
    }

    pub fn rows_mut(&mut self) -> impl Iterator<Item = &mut [T]> {
        self.cells.chunks_mut(self.width.max(1))
    }
}

impl Grid<char> {
    pub fn parse(input: &str) -> Self {
        let rows: Vec<Vec<char>> = input
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.chars().collect())
            .collect();
        Self::from_rows(rows)
    }
}

impl<T: Clone> Grid<T> {
    fn remap(&self, width: usize, height: usize, dest: impl Fn(usize, usize) -> usize) -> Self {
        let mut cells = self.cells.clone();
        for y in 0..self.height {
            for x in 0..self.width {
                cells[dest(x, y)] = self.cells[y * self.width + x].clone();
            }
        }
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn rotate_cw(&self) -> Self {
        self.remap(self.height, self.width, |x, y| {
            x * self.height + (self.height - 1 - y)
        })
    }

    pub fn rotate_ccw(&self) -> Self {
        self.remap(self.height, self.width, |x, y| {
            (self.width - 1 - x) * self.height + y
        })
    }

    pub fn flip_horizontal(&self) -> Self {
        self.remap(self.width, self.height, |x, y| {
            (self.width - 1 - x) + y * self.width
        })
    }

    pub fn flip_vertical(&self) -> Self {
        self.remap(self.width, self.height, |x, y| {
            (self.height - 1 - y) * self.width + x
        })
    }

    pub fn transpose(&self) -> Self {
        self.remap(self.height, self.width, |x, y| x * self.height + y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_rows_builds_row_major() {
        let grid = Grid::from_rows(vec![vec!['a', 'b', 'c'], vec!['d', 'e', 'f']]);

        assert_eq!((grid.width(), grid.height()), (3, 2)); // also catches square-only
        assert_eq!(grid.get(0, 0), Some(&'a'));
        assert_eq!(grid.get(2, 1), Some(&'f'));
        assert_eq!(grid.get(3, 0), None);
        assert_eq!(grid.get(0, 2), None);
    }

    #[test]
    fn from_rows_accepts_empty() {
        let grid: Grid<i32> = Grid::from_rows(vec![]);
        assert_eq!((grid.width(), grid.height()), (0, 0));
    }

    #[test]
    #[should_panic]
    fn from_rows_rejects_ragged() {
        Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5]]);
    }

    #[test]
    fn rotate_cw_square() {
        let grid = Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
        let expected = Grid::from_rows(vec![vec![7, 4, 1], vec![8, 5, 2], vec![9, 6, 3]]);
        assert_eq!(grid.rotate_cw(), expected);
    }

    #[test]
    fn rotate_cw_wide() {
        let grid = Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        let expected = Grid::from_rows(vec![vec![4, 1], vec![5, 2], vec![6, 3]]);
        assert_eq!(grid.rotate_cw(), expected);
    }

    #[test]
    fn rotate_cw_tall() {
        let grid = Grid::from_rows(vec![vec![1, 2], vec![3, 4], vec![5, 6], vec![7, 8]]);
        let expected = Grid::from_rows(vec![vec![7, 5, 3, 1], vec![8, 6, 4, 2]]);
        assert_eq!(grid.rotate_cw(), expected);
    }

    #[test]
    fn rotate_cw_four_times_is_identity() {
        let grid = Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!(grid.rotate_cw().rotate_cw().rotate_cw().rotate_cw(), grid);
    }

    #[test]
    fn rotate_ccw_square() {
        let grid = Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]);
        let expected = Grid::from_rows(vec![vec![3, 6, 9], vec![2, 5, 8], vec![1, 4, 7]]);
        assert_eq!(grid.rotate_ccw(), expected);
    }

    #[test]
    fn rotate_ccw_wide() {
        let grid = Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        let expected = Grid::from_rows(vec![vec![3, 6], vec![2, 5], vec![1, 4]]);
        assert_eq!(grid.rotate_ccw(), expected);
    }

    #[test]
    fn rotate_ccw_tall() {
        let grid = Grid::from_rows(vec![vec![1, 2], vec![3, 4], vec![5, 6], vec![7, 8]]);
        let expected = Grid::from_rows(vec![vec![2, 4, 6, 8], vec![1, 3, 5, 7]]);
        assert_eq!(grid.rotate_ccw(), expected);
    }

    #[test]
    fn rotate_ccw_four_times_is_identity() {
        let grid = Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6]]);
        assert_eq!(
            grid.rotate_ccw().rotate_ccw().rotate_ccw().rotate_ccw(),
            grid
        );
    }

    fn grid_3x2() -> Grid<i32> {
        // 1 2 3
        // 4 5 6
        Grid::from_rows(vec![vec![1, 2, 3], vec![4, 5, 6]])
    }

    // ---- flip_horizontal: mirror columns, x -> width - 1 - x ----

    #[test]
    fn flip_horizontal_mirrors_columns() {
        let expected = Grid::from_rows(vec![vec![3, 2, 1], vec![6, 5, 4]]);
        assert_eq!(grid_3x2().flip_horizontal(), expected);
    }

    #[test]
    fn flip_horizontal_keeps_dimensions() {
        let flipped = grid_3x2().flip_horizontal();
        assert_eq!((flipped.width(), flipped.height()), (3, 2));
    }

    #[test]
    fn flip_horizontal_is_involution() {
        let grid = grid_3x2();
        assert_eq!(grid.flip_horizontal().flip_horizontal(), grid);
    }

    // ---- flip_vertical: mirror rows, y -> height - 1 - y ----

    #[test]
    fn flip_vertical_mirrors_rows() {
        let expected = Grid::from_rows(vec![vec![4, 5, 6], vec![1, 2, 3]]);
        assert_eq!(grid_3x2().flip_vertical(), expected);
    }

    #[test]
    fn flip_vertical_keeps_dimensions() {
        let flipped = grid_3x2().flip_vertical();
        assert_eq!((flipped.width(), flipped.height()), (3, 2));
    }

    #[test]
    fn flip_vertical_is_involution() {
        let grid = grid_3x2();
        assert_eq!(grid.flip_vertical().flip_vertical(), grid);
    }

    // ---- transpose: (x, y) -> (y, x) ----

    #[test]
    fn transpose_swaps_dimensions_and_cells() {
        // 1 4
        // 2 5
        // 3 6
        let expected = Grid::from_rows(vec![vec![1, 4], vec![2, 5], vec![3, 6]]);
        assert_eq!(grid_3x2().transpose(), expected);
    }

    #[test]
    fn transpose_is_involution() {
        let grid = grid_3x2();
        assert_eq!(grid.transpose().transpose(), grid);
    }

    // ---- degenerate shapes ----

    #[test]
    fn single_row_operations() {
        let row = Grid::from_rows(vec![vec![1, 2, 3, 4]]);

        assert_eq!(
            row.flip_horizontal(),
            Grid::from_rows(vec![vec![4, 3, 2, 1]])
        );
        assert_eq!(row.flip_vertical(), row);
        assert_eq!(
            row.transpose(),
            Grid::from_rows(vec![vec![1], vec![2], vec![3], vec![4]])
        );
    }

    #[test]
    fn single_column_operations() {
        let column = Grid::from_rows(vec![vec![1], vec![2], vec![3]]);

        assert_eq!(column.flip_horizontal(), column);
        assert_eq!(
            column.flip_vertical(),
            Grid::from_rows(vec![vec![3], vec![2], vec![1]])
        );
        assert_eq!(column.transpose(), Grid::from_rows(vec![vec![1, 2, 3]]));
    }

    #[test]
    fn single_cell_is_unchanged_by_everything() {
        let cell = Grid::from_rows(vec![vec![7]]);

        assert_eq!(cell.flip_horizontal(), cell);
        assert_eq!(cell.flip_vertical(), cell);
        assert_eq!(cell.transpose(), cell);
    }

    // ---- relations between the primitives ----
    // These are the strongest checks: they catch a method that is a correct
    // permutation but the wrong one (e.g. flip_vertical implemented as transpose).

    #[test]
    fn transpose_equals_rotate_cw_then_flip_horizontal() {
        let grid = grid_3x2();
        assert_eq!(grid.rotate_cw().flip_horizontal(), grid.transpose());
    }

    #[test]
    fn transpose_equals_flip_vertical_then_rotate_cw() {
        let grid = grid_3x2();
        assert_eq!(grid.flip_vertical().rotate_cw(), grid.transpose());
    }

     fn grid_3x3() -> Grid<i32> {
        // value = y * 3 + x, so every cell encodes its own coordinates
        Grid::from_fn(3, 3, |x, y| (y * 3 + x) as i32)
    }

    // ---- new / from_fn ----

    #[test]
    fn new_fills_every_cell() {
        let grid = Grid::new(3, 2, 'x');
        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid.iter().count(), 6);
        assert!(grid.iter().all(|(_, _, &c)| c == 'x'));
    }

    #[test]
    fn from_fn_receives_x_then_y() {
        let grid = Grid::from_fn(3, 2, |x, y| (x, y));
        assert_eq!(grid.get(0, 0), Some(&(0, 0)));
        assert_eq!(grid.get(2, 1), Some(&(2, 1)));
        assert_eq!((grid.width(), grid.height()), (3, 2));
    }

    #[test]
    fn from_fn_with_zero_width_has_no_cells() {
        let grid = Grid::from_fn(0, 3, |x, y| (x, y));
        assert!(grid.is_empty());
        assert_eq!((grid.width(), grid.height()), (0, 3));
    }

    // ---- bounds ----

    #[test]
    fn in_bounds_matches_grid_extent() {
        let grid = grid_3x2();
        assert!(grid.in_bounds(0, 0));
        assert!(grid.in_bounds(2, 1));
        assert!(!grid.in_bounds(3, 1)); // one past the right edge
        assert!(!grid.in_bounds(2, 2)); // one past the bottom edge
        assert!(!grid.in_bounds(usize::MAX, 0));
    }

    #[test]
    fn in_bounds_agrees_with_get() {
        let grid = grid_3x2();
        for y in 0..4 {
            for x in 0..5 {
                assert_eq!(grid.in_bounds(x, y), grid.get(x, y).is_some(), "({x}, {y})");
            }
        }
    }

    #[test]
    fn is_empty_only_when_no_cells() {
        assert!(Grid::<i32>::from_rows(vec![]).is_empty());
        assert!(Grid::<i32>::new(0, 4, 0).is_empty());
        assert!(!Grid::<i32>::new(1, 1, 0).is_empty());
    }

    // ---- get / get_mut / set ----

    #[test]
    fn get_rejects_x_at_width_on_multirow_grid() {
        let grid = grid_3x2();
        assert_eq!(grid.get(3, 0), None); // the old bug wrapped this to (0, 1)
        assert_eq!(grid.get(0, 2), None);
    }

    #[test]
    fn get_mut_returns_mutable_cell() {
        let mut grid = grid_3x2();
        *grid.get_mut(1, 1).unwrap() = 50;
        assert_eq!(grid.get(1, 1), Some(&50));
        assert_eq!(grid.get_mut(3, 0), None);
        assert_eq!(grid.get_mut(0, 2), None);
    }

    #[test]
    fn set_overwrites_without_row_wrap() {
        let mut grid = grid_3x2();
        grid.set(2, 0, 30);
        assert_eq!(grid.get(2, 0), Some(&30));
        assert_eq!(grid.get(0, 1), Some(&4)); // neighbour untouched
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn set_panics_out_of_bounds() {
        let mut grid = grid_3x2();
        grid.set(3, 0, 0);
    }

    #[test]
    fn get_signed_handles_negative_and_out_of_bounds() {
        let grid = grid_3x2();
        assert_eq!(grid.get_signed(0, 0), Some(&1));
        assert_eq!(grid.get_signed(2, 1), Some(&6));
        assert_eq!(grid.get_signed(-1, 0), None);
        assert_eq!(grid.get_signed(0, -1), None);
        assert_eq!(grid.get_signed(3, 0), None);
        assert_eq!(grid.get_signed(0, 2), None);
        assert_eq!(grid.get_signed(isize::MIN, 0), None);
        assert_eq!(grid.get_signed(0, isize::MIN), None);
    }

    // ---- neighbors ----

    #[test]
    fn neighbors4_counts_depend_on_position() {
        let grid = grid_3x3();
        assert_eq!(grid.neighbors4(0, 0).count(), 2); // corner
        assert_eq!(grid.neighbors4(1, 0).count(), 3); // edge
        assert_eq!(grid.neighbors4(1, 1).count(), 4); // interior
    }

    #[test]
    fn neighbors4_of_interior_cell() {
        let grid = grid_3x3();
        let mut coords: Vec<_> = grid.neighbors4(1, 1).map(|(x, y, _)| (x, y)).collect();
        coords.sort();
        assert_eq!(coords, vec![(0, 1), (1, 0), (1, 2), (2, 1)]);
    }

    #[test]
    fn neighbors4_of_corner_excludes_out_of_bounds() {
        let grid = grid_3x3();
        let mut coords: Vec<_> = grid.neighbors4(0, 0).map(|(x, y, _)| (x, y)).collect();
        coords.sort();
        assert_eq!(coords, vec![(0, 1), (1, 0)]);
    }

    #[test]
    fn neighbors_yield_values_matching_coordinates() {
        let grid = grid_3x3();
        for (x, y, &value) in grid.neighbors8(1, 1) {
            assert_eq!(grid.get(x, y), Some(&value));
            assert_eq!(value, (y * 3 + x) as i32);
        }
    }

    #[test]
    fn neighbors_diagonal_counts_and_coords() {
        let grid = grid_3x3();
        assert_eq!(grid.neighbors_diagonal(0, 0).count(), 1);
        assert_eq!(grid.neighbors_diagonal(1, 0).count(), 2);
        assert_eq!(grid.neighbors_diagonal(1, 1).count(), 4);

        let mut coords: Vec<_> = grid
            .neighbors_diagonal(1, 1)
            .map(|(x, y, _)| (x, y))
            .collect();
        coords.sort();
        assert_eq!(coords, vec![(0, 0), (0, 2), (2, 0), (2, 2)]);
    }

    #[test]
    fn neighbors8_counts_depend_on_position() {
        let grid = grid_3x3();
        assert_eq!(grid.neighbors8(0, 0).count(), 3);
        assert_eq!(grid.neighbors8(1, 0).count(), 5);
        assert_eq!(grid.neighbors8(1, 1).count(), 8);
    }

    #[test]
    fn neighbors8_is_ortho_plus_diagonal() {
        let grid = grid_3x3();
        let mut all: Vec<_> = grid.neighbors8(1, 1).map(|(x, y, _)| (x, y)).collect();
        let mut split: Vec<_> = grid
            .neighbors4(1, 1)
            .chain(grid.neighbors_diagonal(1, 1))
            .map(|(x, y, _)| (x, y))
            .collect();
        all.sort();
        split.sort();
        assert_eq!(all, split);
    }

    // ---- iteration ----

    #[test]
    fn positions_yields_row_major_xy() {
        let positions: Vec<_> = grid_3x2().positions().collect();
        assert_eq!(
            positions,
            vec![(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)]
        );
    }

    #[test]
    fn iter_pairs_coordinates_with_values() {
        let items: Vec<_> = grid_3x2().iter().map(|(x, y, &v)| (x, y, v)).collect();
        assert_eq!(
            items,
            vec![(0, 0, 1), (1, 0, 2), (2, 0, 3), (0, 1, 4), (1, 1, 5), (2, 1, 6)]
        );
    }

    #[test]
    fn find_returns_first_match_in_row_major_order() {
        let grid = Grid::from_rows(vec![vec!['.', '#', '#'], vec!['#', '.', '#']]);
        assert_eq!(grid.find(|&c| c == '#'), Some((1, 0))); // (0, 1) would be column-major
        assert_eq!(grid.find(|&c| c == 'x'), None);
    }

    #[test]
    fn find_all_returns_every_match_in_order() {
        let grid = Grid::from_rows(vec![vec!['.', '#', '#'], vec!['#', '.', '#']]);
        assert_eq!(
            grid.find_all(|&c| c == '#'),
            vec![(1, 0), (2, 0), (0, 1), (2, 1)]
        );
        assert!(grid.find_all(|&c| c == 'x').is_empty());
    }

    #[test]
    fn map_keeps_coordinates_and_can_change_type() {
        let grid = grid_3x2();
        let labelled = grid.map(|x, y, &v| (x, y, v * 10));
        assert_eq!(labelled.get(2, 1), Some(&(2, 1, 60)));
        assert_eq!((labelled.width(), labelled.height()), (3, 2));

        let even = grid.map(|_, _, &v| v % 2 == 0);
        assert_eq!(even.get(0, 0), Some(&false));
        assert_eq!(even.get(1, 0), Some(&true));
    }

    // ---- rows / rows_mut ----

    #[test]
    fn rows_yields_slices_in_order() {
        let grid = grid_3x2();
        let rows: Vec<&[i32]> = grid.rows().collect();
        assert_eq!(rows, vec![&[1, 2, 3][..], &[4, 5, 6][..]]);
    }

    #[test]
    fn rows_of_zero_width_grid_is_empty() {
        let grid: Grid<i32> = Grid::from_rows(vec![vec![], vec![]]);
        assert_eq!((grid.width(), grid.height()), (0, 2));
        assert_eq!(grid.rows().count(), 0); // no chunks(0) panic
    }

    #[test]
    fn rows_mut_mutates_by_coordinate() {
        let mut grid = grid_3x2();
        assert_eq!(grid.rows_mut().count(), 2);
        grid.rows_mut().nth(1).unwrap()[2] = 60;
        assert_eq!(grid.get(2, 1), Some(&60));
    }

    // ---- parse ----

    #[test]
    fn parse_builds_char_grid() {
        let grid = Grid::parse("ab\ncd\n");
        assert_eq!((grid.width(), grid.height()), (2, 2));
        assert_eq!(grid.get(0, 0), Some(&'a'));
        assert_eq!(grid.get(1, 1), Some(&'d'));
    }

    #[test]
    fn parse_skips_blank_lines() {
        let grid = Grid::parse("ab\n\ncd");
        assert_eq!((grid.width(), grid.height()), (2, 2));
        assert_eq!(grid.get(0, 1), Some(&'c'));
    }

    #[test]
    fn parse_of_empty_input_is_empty() {
        assert!(Grid::parse("").is_empty());
    }

    // ---- direction constants ----

    #[test]
    fn direction_constants_are_consistent() {
        assert_eq!(ORTHO.len(), 4);
        assert_eq!(DIAGONALS.len(), 4);
        assert_eq!(ALL.len(), 8);

        let mut all = ALL.to_vec();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 8, "ALL must not contain duplicates");
        assert!(!all.contains(&(0, 0)));

        let mut split: Vec<_> = ORTHO.iter().chain(DIAGONALS.iter()).copied().collect();
        split.sort();
        let mut expected = ALL.to_vec();
        expected.sort();
        assert_eq!(split, expected);
    }
}
