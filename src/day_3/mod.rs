#![allow(dead_code)]

use std::str::Chars;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Point {
    pub x: usize,
    pub y: usize,
    pub val: char,
}

impl Point {
    pub fn new(x: usize, y: usize, val: char) -> Self {
        Self { x, y, val }
    }

    pub fn xy(&self) -> String {
        format!("({},{})", self.x, self.y)
    }

    pub fn is_tree(&self) -> bool {
        self.val == '#'
    }

    pub fn x_offset_from(&self, other: &Self) -> isize {
        other.x.cast_signed() - self.x.cast_signed()
    }

    pub fn y_offset_from(&self, other: Self) -> usize {
        other.y - self.y
    }

    /// Determines slope of edge vector and [`rotates clockwise by 90 deg`].
    ///
    /// [`rotates clockwise by 90 deg`]: https://en.wikipedia.org/wiki/2D_rotation#Common_2D_rotations
    pub fn rotate_edge(&self, other: &Self) -> (isize, isize) {
        let dx = other.x as isize - self.x as isize;
        let dy = other.y as isize - self.y as isize;

        (-dy, dx) // offsets `(point.x, point.y)`
    }

    // ??
    pub fn rotate_edge_180(&self, other: &Self) -> (isize, isize) {
        let dx = other.x as isize - self.x as isize;
        let dy = other.y as isize - self.y as isize;

        (dy, -dx)
    }
}

#[derive(Debug)]
pub struct Row {
    points: Vec<Point>,
}

impl Row {
    pub fn new(y: usize, row: Chars<'_>) -> Self {
        let points = row.enumerate().map(|(x, p)| Point::new(x, y, p)).collect();

        Self { points }
    }

    pub fn get_next(&self, curr: &Point) -> Option<Point> {
        self.points
            .iter()
            .skip_while(|p| p.x <= curr.x || !p.is_tree())
            .collect::<Vec<_>>()
            .first()
            .map(|v| **v)
    }
}

#[derive(Debug)]
pub struct Map(Vec<Row>);

impl Map {
    pub fn new(lines: &[String]) -> Self {
        Self(
            lines
                .iter()
                .enumerate()
                .map(|(y, line)| Row::new(y, line.chars()))
                .collect::<Vec<_>>(),
        )
    }

    pub fn is_aligned_box(&self, a: &Point, b: &Point) -> bool {
        // TODO this conversion seems iffy!
        let p_diff = a.x_offset_from(b) as usize;
        self.is_valid_offset(a, p_diff)
            && self.tree_at(a.x, a.y + p_diff)
            && self.tree_at(b.x, b.y + p_diff)
    }

    pub fn is_rotated_box(&self, a: &Point, b: &Point) -> bool {
        if a.x == 0 || b.y >= self.max_y() {
            return false;
        }

        let (dx, dy) = a.rotate_edge(b);
        let op = [
            a.x as isize + dx,
            a.y as isize + dy,
            b.x as isize + dx,
            b.y as isize + dy,
        ];

        !op.iter().any(|p| p.is_negative())
            && !op.iter().any(|p| *p > self.max_y() as isize)
            && self.tree_at(op[0] as _, op[1] as _)
            && self.tree_at(op[2] as _, op[3] as _)
    }

    pub fn tree_at(&self, x: usize, y: usize) -> bool {
        self.get_point_at(x, y).is_some_and(|p| p.is_tree())
    }

    pub fn get_point_at(&self, x: usize, y: usize) -> Option<Point> {
        (self.max_y() >= y && self.0[y].points.len() >= x).then_some(self.0[y].points[x])
    }

    pub fn max_y(&self) -> usize {
        self.0.len() - 1
    }

    pub fn is_valid_offset(&self, p: &Point, offset: usize) -> bool {
        self.max_y() - p.y >= offset
    }
}

pub fn count_rotated_boxes(lines: &[String]) -> usize {
    let map = Map::new(lines);
    let mut boxes = 0;
    let mut row_idx = 0;
    let mut prev;

    while row_idx < map.max_y() {
        let row = map.0[row_idx].points.clone();
        let mut n = 1;
        while row_idx + n < map.max_y() {
            let next_row = &map.0[row_idx + n];

            for p_curr in row.clone() {
                if !p_curr.is_tree() {
                    continue;
                }

                prev = p_curr;
                while let Some(p_pair) = next_row.get_next(&prev) {
                    if map.is_rotated_box(&p_curr, &p_pair) {
                        boxes += 1;
                    }

                    prev = p_pair;
                }
            }
            n += 1;
        }
        row_idx += 1;
    }

    boxes
}

pub fn count_aligned_boxes(lines: &[String]) -> usize {
    let mut boxes = 0;
    let map = Map::new(lines);

    for row in &map.0 {
        for p_curr in row.points.clone() {
            if !p_curr.is_tree() {
                continue;
            }
            let mut prev = p_curr;
            while let Some(p_pair) = row.get_next(&prev) {
                if map.is_aligned_box(&p_curr, &p_pair) {
                    boxes += 1;
                }

                prev = p_pair;
            }
        }
    }

    boxes
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::utils::*;

    const DAY: &str = "day_3";

    #[test]
    fn part_1() {
        let lines = get_input_lines(DAY, "puzzle-input");
        let boxes = count_aligned_boxes(&lines);
        assert_eq!(boxes, 290);

        println!("part_1 boxes: {}", boxes);
    }

    #[test]
    fn part_2() {
        let lines = get_input_lines(DAY, "puzzle-input");
        let mut boxes = count_aligned_boxes(&lines);
        boxes += count_rotated_boxes(&lines);
        assert_eq!(boxes, 1115);

        println!("part_2 boxes: {}", boxes);
    }

    #[test]
    fn test_part_2() {
        let lines_7 = get_input_lines(DAY, "test-input-7");
        let lines_8 = get_input_lines(DAY, "test-input-8");
        let lines_9 = get_input_lines(DAY, "test-input-9");
        let lines_11 = get_input_lines(DAY, "test-input-11");
        let lines_10 = get_input_lines(DAY, "test-input-10");

        let mut boxes_7 = count_rotated_boxes(&lines_7);
        boxes_7 += count_aligned_boxes(&lines_7);
        let mut boxes_8 = count_rotated_boxes(&lines_8);
        boxes_8 += count_aligned_boxes(&lines_8);
        let mut boxes_9 = count_rotated_boxes(&lines_9);
        boxes_9 += count_aligned_boxes(&lines_9);
        let mut boxes_10 = count_rotated_boxes(&lines_10);
        boxes_10 += count_aligned_boxes(&lines_10);
        let mut boxes_11 = count_rotated_boxes(&lines_11);
        boxes_11 += count_aligned_boxes(&lines_11);

        assert_eq!(boxes_7, 1);
        assert_eq!(boxes_8, 1);
        assert_eq!(boxes_9, 5);
        assert_eq!(boxes_10, 196);
        assert_eq!(boxes_11, 6);
    }

    #[test]
    fn test_part_1() {
        let lines_1 = get_input_lines(DAY, "test-input-1");
        let lines_2 = get_input_lines(DAY, "test-input-2");
        let lines_3 = get_input_lines(DAY, "test-input-3");
        let lines_4 = get_input_lines(DAY, "test-input-4");
        let lines_5 = get_input_lines(DAY, "test-input-5");
        let lines_6 = get_input_lines(DAY, "test-input-6");

        let boxes_1 = count_aligned_boxes(&lines_1);
        let boxes_2 = count_aligned_boxes(&lines_2);
        let boxes_3 = count_aligned_boxes(&lines_3);
        let boxes_4 = count_aligned_boxes(&lines_4);
        let boxes_5 = count_aligned_boxes(&lines_5);
        let boxes_6 = count_aligned_boxes(&lines_6);

        assert_eq!(boxes_1, 1);
        assert_eq!(boxes_2, 1);
        assert_eq!(boxes_3, 1);
        assert_eq!(boxes_4, 1);
        assert_eq!(boxes_5, 30);
        assert_eq!(boxes_6, 5);
    }
}
