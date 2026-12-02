use std::ops::{Add, AddAssign, Index, IndexMut, Sub, SubAssign};

/// 2D integer coordinate (`x` = column, `y` = row).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    #[inline]
    pub const fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    #[inline]
    pub const fn manhattan(self, other: Self) -> isize {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    #[inline]
    pub const fn step(self, dir: Dir4) -> Self {
        let d = dir.delta();
        Self {
            x: self.x + d.x,
            y: self.y + d.y,
        }
    }

    #[inline]
    pub const fn step_n(self, dir: Dir4, n: isize) -> Self {
        let d = dir.delta();
        Self {
            x: self.x + d.x * n,
            y: self.y + d.y * n,
        }
    }

    #[inline]
    pub const fn neighbors4(self) -> [Self; 4] {
        [
            Self::new(self.x, self.y - 1),
            Self::new(self.x + 1, self.y),
            Self::new(self.x, self.y + 1),
            Self::new(self.x - 1, self.y),
        ]
    }

    #[inline]
    pub const fn neighbors8(self) -> [Self; 8] {
        [
            Self::new(self.x, self.y - 1),
            Self::new(self.x + 1, self.y - 1),
            Self::new(self.x + 1, self.y),
            Self::new(self.x + 1, self.y + 1),
            Self::new(self.x, self.y + 1),
            Self::new(self.x - 1, self.y + 1),
            Self::new(self.x - 1, self.y),
            Self::new(self.x - 1, self.y - 1),
        ]
    }
}

impl Add for Point {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for Point {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Point {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

/// Cardinal directions in screen coordinates (`North` = `-y`, `South` = `+y`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir4 {
    North,
    East,
    South,
    West,
}

impl Dir4 {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    #[inline]
    pub const fn delta(self) -> Point {
        match self {
            Self::North => Point::new(0, -1),
            Self::East => Point::new(1, 0),
            Self::South => Point::new(0, 1),
            Self::West => Point::new(-1, 0),
        }
    }

    #[inline]
    pub const fn turn_right(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    #[inline]
    pub const fn turn_left(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    #[inline]
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    #[inline]
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            '^' | 'U' | 'u' | 'N' | 'n' => Some(Self::North),
            '>' | 'R' | 'r' | 'E' | 'e' => Some(Self::East),
            'v' | 'V' | 'D' | 'd' | 'S' | 's' => Some(Self::South),
            '<' | 'L' | 'l' | 'W' | 'w' => Some(Self::West),
            _ => None,
        }
    }
}

/// Dense row-major 2D grid indexed by `Point`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    pub data: Vec<T>,
}

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, fill: T) -> Self {
        Self {
            width,
            height,
            data: vec![fill; width * height],
        }
    }

    pub fn from_lines(input: &str, mut map: impl FnMut(char) -> T) -> Self {
        let rows: Vec<&str> = input.lines().filter(|l| !l.is_empty()).collect();
        let height = rows.len();
        let width = rows.first().map_or(0, |r| r.chars().count());
        let mut data = Vec::with_capacity(width * height);
        for row in rows {
            for ch in row.chars() {
                data.push(map(ch));
            }
            debug_assert_eq!(row.chars().count(), width, "jagged grid row");
        }
        Self {
            width,
            height,
            data,
        }
    }

    pub fn rotate_cw(&self) -> Self {
        if self.width == 0 || self.height == 0 {
            return Self {
                width: self.height,
                height: self.width,
                data: Vec::new(),
            };
        }
        let mut out = Vec::with_capacity(self.data.len());
        for x in 0..self.width {
            for y in (0..self.height).rev() {
                out.push(self.data[y * self.width + x].clone());
            }
        }
        Self {
            width: self.height,
            height: self.width,
            data: out,
        }
    }

    pub fn transpose(&self) -> Self {
        let mut out = Vec::with_capacity(self.data.len());
        for x in 0..self.width {
            for y in 0..self.height {
                out.push(self.data[y * self.width + x].clone());
            }
        }
        Self {
            width: self.height,
            height: self.width,
            data: out,
        }
    }
}

impl Grid<u8> {
    pub fn from_bytes(input: &str) -> Self {
        let rows: Vec<&[u8]> = input
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::as_bytes)
            .collect();
        let height = rows.len();
        let width = rows.first().map_or(0, |r| r.len());
        let mut data = Vec::with_capacity(width * height);
        for row in rows {
            debug_assert_eq!(row.len(), width, "jagged byte grid row");
            data.extend_from_slice(row);
        }
        Self {
            width,
            height,
            data,
        }
    }
}

impl<T> Grid<T> {
    #[inline]
    pub fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.width && (p.y as usize) < self.height
    }

    #[inline]
    fn idx(&self, p: Point) -> Option<usize> {
        if self.in_bounds(p) {
            Some((p.y as usize) * self.width + (p.x as usize))
        } else {
            None
        }
    }

    #[inline]
    pub fn get(&self, p: Point) -> Option<&T> {
        self.idx(p).map(|i| &self.data[i])
    }

    #[inline]
    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        self.idx(p).map(|i| &mut self.data[i])
    }

    pub fn find(&self, target: &T) -> Option<Point>
    where
        T: PartialEq,
    {
        self.iter()
            .find_map(|(p, val)| (val == target).then_some(p))
    }

    pub fn find_all(&self, target: &T) -> Vec<Point>
    where
        T: PartialEq,
    {
        self.iter()
            .filter_map(|(p, val)| (val == target).then_some(p))
            .collect()
    }

    pub fn neighbors4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbors4().into_iter().filter(|&n| self.in_bounds(n))
    }

    pub fn neighbors8(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbors8().into_iter().filter(|&n| self.in_bounds(n))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.data.iter().enumerate().map(|(i, val)| {
            let x = (i % self.width) as isize;
            let y = (i / self.width) as isize;
            (Point::new(x, y), val)
        })
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    #[inline]
    fn index(&self, p: Point) -> &Self::Output {
        let i = self.idx(p).expect("point out of grid bounds");
        &self.data[i]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, p: Point) -> &mut Self::Output {
        let i = self.idx(p).expect("point out of grid bounds");
        &mut self.data[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_and_dir_ops() {
        let p = Point::new(2, 3);
        assert_eq!(p.step(Dir4::North), Point::new(2, 2));
        assert_eq!(p.step_n(Dir4::East, 4), Point::new(6, 3));
        assert_eq!(p.manhattan(Point::new(-1, 5)), 5);
        assert_eq!(Dir4::North.turn_right().turn_right(), Dir4::South);
        assert_eq!(Dir4::from_char('^'), Some(Dir4::North));
    }

    #[test]
    fn grid_parse_neighbors_and_rotate() {
        let g = Grid::from_bytes("S..\n.#E\n");
        assert_eq!(g.width, 3);
        assert_eq!(g.height, 2);
        assert_eq!(g.find(&b'S'), Some(Point::new(0, 0)));
        assert_eq!(g.find(&b'E'), Some(Point::new(2, 1)));
        assert_eq!(g.neighbors4(Point::new(0, 0)).count(), 2);
        assert_eq!(g.neighbors8(Point::new(1, 0)).count(), 5);

        let rot = g.rotate_cw();
        assert_eq!(rot.width, 2);
        assert_eq!(rot.height, 3);
        assert_eq!(rot[Point::new(1, 0)], b'S');
        assert_eq!(rot[Point::new(0, 2)], b'E');
    }
}
