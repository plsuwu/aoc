#![allow(dead_code)]

pub struct Lexer<'a> {
    pub input: &'a str,
    pub seq: &'a str,
    pub in_pos: usize,
    pub seq_pos: usize,
    pub steps: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str, seq: &'a str) -> Self {
        Self {
            input,
            seq,
            in_pos: 0,
            seq_pos: 0,
            steps: 0,
        }
    }

    pub fn get_dist(&mut self) -> usize {
        for ch in self.input.chars() {
            self.find_next(|nc| nc == ch);
        }

        self.steps
    }

    fn find_next(&mut self, pred: impl Fn(char) -> bool) {
        if let Some(idx) = self.seq.find(pred) {
            if self.peek_seq_at(idx) == self.peek_seq_at(self.seq_pos) {
                self.step_through(self.seq.len());
                return;
            }

            if idx < self.seq_pos {
                let offset = (self.seq.len()).abs_diff(self.seq_pos);
                self.step_through(offset);
            }

            self.step_through(idx.abs_diff(self.seq_pos));
        }
    }

    fn step_through(&mut self, s: usize) {
        self.in_pos += 1;
        self.steps += s;
        self.seq_pos = (self.seq_pos + s) % 6;
    }

    fn peek_input_at(&self, pos: usize) -> Option<char> {
        self.input[pos..].chars().next()
    }

    fn peek_seq_at(&self, pos: usize) -> Option<char> {
        self.seq[pos..].chars().next()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::utils::*;

    const DAY: &str = "day_two";
    const P1_SEQ: &str = "roygbv";

    #[test]
    fn test_dataset_part_1() {
        let obbvb = "obbvb";
        let roygbv = "roygbv";
        let vbgyor = "vbgyor";
        let vvvvvv = "vvvvvv";

        let mut lex_obbvb = Lexer::new(obbvb, P1_SEQ);
        let mut lex_vbgyor = Lexer::new(vbgyor, P1_SEQ);
        let mut lex_roygbv = Lexer::new(roygbv, P1_SEQ);
        let mut lex_vvvvvv = Lexer::new(vvvvvv, P1_SEQ);

        assert_eq!(lex_obbvb.get_dist(), 16);
        assert_eq!(lex_roygbv.get_dist(), 11);
        assert_eq!(lex_vbgyor.get_dist(), 30);
        assert_eq!(lex_vvvvvv.get_dist(), 35);
    }

    #[test]
    fn part_1() {
        let lines = get_input_lines(DAY, REAL_INPUT_FILENAME);
        let data = &lines[0];

        let mut l = Lexer::new(data, P1_SEQ);
        let dist = l.get_dist();
        assert_eq!(dist, 3681);

        println!("result p1: {}", dist);
    }
}
