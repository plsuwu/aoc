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

    pub fn x_offset_from(&self, other: &Self) -> usize {
        other.x - self.x
    }

    pub fn y_offset_from(&self, other: Self) -> usize {
        other.y - self.y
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
        let p_diff = a.x_offset_from(b);
        self.is_valid_offset(a, p_diff)
            && self.tree_at(a.x, a.y + p_diff)
            && self.tree_at(b.x, b.y + p_diff)
    }

    pub fn tree_at(&self, x: usize, y: usize) -> bool {
        self.max_y() >= y && self.0[y].points.len() >= x && self.0[y].points[x].is_tree()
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

pub fn count_aligned_boxes(lines: Vec<String>) -> usize {
    let mut boxes = 0;
    let map = Map::new(&lines);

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
        let boxes = count_aligned_boxes(lines);
        assert_eq!(boxes, 290);
    }

    #[test]
    fn test_part_1() {
        let lines_1 = get_input_lines(DAY, "test-input-1");
        let lines_2 = get_input_lines(DAY, "test-input-2");
        let lines_3 = get_input_lines(DAY, "test-input-3");
        let lines_4 = get_input_lines(DAY, "test-input-4");
        let lines_5 = get_input_lines(DAY, "test-input-5");
        let lines_6 = get_input_lines(DAY, "test-input-6");

        let boxes_1 = count_aligned_boxes(lines_1);
        let boxes_2 = count_aligned_boxes(lines_2);
        let boxes_3 = count_aligned_boxes(lines_3);
        let boxes_4 = count_aligned_boxes(lines_4);
        let boxes_5 = count_aligned_boxes(lines_5);
        let boxes_6 = count_aligned_boxes(lines_6);

        assert_eq!(boxes_1, 1);
        assert_eq!(boxes_2, 1);
        assert_eq!(boxes_3, 1);
        assert_eq!(boxes_4, 1);
        assert_eq!(boxes_5, 30);
        assert_eq!(boxes_6, 5);
    }
}
