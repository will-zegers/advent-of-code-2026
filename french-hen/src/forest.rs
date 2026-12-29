use crate::square::{Point, Square};

const TREE: char = '#';

pub struct Forest {
    n_rows: usize,
    n_columns: usize,
    pub data: Vec<String>,
}

impl Forest {
    pub fn new(contents: String) -> Self {
        let data: Vec<_> = contents.lines().map(String::from).collect();
        assert!(Self::column_sizes(&data));

        Self {
            n_rows: data.len(),
            n_columns: data[0].len(),
            data,
        }
    }

    pub fn count_squares(&self, include_rotations: bool) -> usize {
        let mut count = 0;
        for i in 0 .. self.n_rows - 1 {
            for j in 0 .. self.n_columns - 1 {
                count += self.check_for_squares(Point::new(j, i), include_rotations);
            }
        }

        count
    }

    fn column_sizes(data: &Vec<String>) -> bool {
        let n_columns = data[0].len();

        for row in data {
            if row.len() != n_columns {
                eprintln!("Error: Unequal row lengths in file");
                return false;
            }
        }
        true
    }

    fn check_for_squares(&self, corner: Point, include_rotations: bool) -> usize {
        if !self.is_tree(corner) { return 0; }

        let mut count = 0;
        for length in 1 .. self.n_columns {
            let square = Square::new(corner, length);
            if self.is_square(&square) { count += 1; } // check for non-rotated square

            if include_rotations {
                for i in 1..length {
                    let vector = (length - i, i);
                    match square.rotate(vector) {
                        Ok(rotated) => {
                            if self.is_square(&rotated) { count += 1; }
                        }
                        Err(_) => {},
                    }
                }
            }
        }

        count
    }

    fn is_square(&self, square: &Square) -> bool {
        for c in square.corners {
            if !self.is_tree(c) { 
                return false;
            }
        }

        true
    }

    fn is_tree(&self, corner: Point) -> bool {
        if corner.x >= self.n_columns || corner.y >= self.n_rows { return false; }

        self.at(corner.y, corner.x) == TREE
    }

    #[inline]
    fn at(&self, i: usize, j: usize) -> char {
        self.data[i].chars().nth(j).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase {
        data: String,
        expected: usize,
    }

    #[test]
    fn test_1_square() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#...#\n",
                    ".....\n",
                    ".....\n",
                    ".....\n",
                    "#...#\n",
                ).to_string(),
                expected: 1,
            },
            TestCase {
                data: concat!(
                    ".#..#\n",
                    ".....\n",
                    ".....\n",
                    ".#..#\n",
                    ".....\n",
                ).to_string(),
                expected: 1,
            },
            TestCase {
                data: concat!(
                    ".....\n",
                    ".....\n",
                    ".##..\n",
                    ".##..\n",
                    ".....\n",
                ).to_string(),
                expected: 1,
            },
            TestCase {
                data: concat!(
                    "#.###\n",
                    ".##.#\n",
                    "##.##\n",
                    ".#.#.\n",
                    ".##.#\n",
                ).to_string(),
                expected: 1,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(false);
            assert_eq!(count, tc.expected);
        }
    }

    #[test]
    fn test_2_squares() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#..#\n",
                    ".##.\n",
                    ".##.\n",
                    "#..#\n",
                ).to_string(),
                expected: 2,
            },
            TestCase {
                data: concat!(
                    "#...#\n",
                    ".....\n",
                    "..#.#\n",
                    ".....\n",
                    "#.#.#\n",
                ).to_string(),
                expected: 2,
            },
            TestCase {
                data: concat!(
                    "#...#..\n",
                    ".......\n",
                    "..#...#\n",
                    ".......\n",
                    "#...#..\n",
                    ".......\n",
                    "..#...#\n",
                ).to_string(),
                expected: 2,
            },
            TestCase {
                data: concat!(
                    ".##..\n",
                    ".##.#\n",
                    ".....\n",
                    "#.##.\n",
                    "..##.\n",
                ).to_string(),
                expected: 2,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(false);
            assert_eq!(count, tc.expected);
        }
    }

    #[test]
    fn test_5_squares() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#.#.#\n",
                    ".....\n",
                    "#.#.#\n",
                    ".....\n",
                    "#.#.#\n",
                ).to_string(),
                expected: 5,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(false);
            assert_eq!(count, tc.expected);
        }
    }

    #[test]
    fn test_30_squares() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#####\n",
                    "#####\n",
                    "#####\n",
                    "#####\n",
                    "#####\n",
                ).to_string(),
                expected: 30,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(false);
            assert_eq!(count, tc.expected);
        }
    }

    #[test]
    fn test_rotated_1_square() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#...#\n",
                    ".....\n",
                    ".....\n",
                    ".....\n",
                    "#...#\n",
                ).to_string(),
                expected: 1,
            },
            TestCase {
                data: concat!(
                    ".#...\n",
                    "....#\n",
                    ".....\n",
                    "#....\n",
                    "...#.\n",
                ).to_string(),
                expected: 1,
            },
            TestCase {
                data: concat!(
                    "..#..\n",
                    ".....\n",
                    "#...#\n",
                    ".....\n",
                    "..#..\n",
                ).to_string(),
                expected: 1,
            },
            TestCase {
                data: concat!(
                    "....#..\n",
                    ".......\n",
                    "#......\n",
                    ".......\n",
                    "......#\n",
                    ".......\n",
                    "..#....\n",
                ).to_string(),
                expected: 1,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(true);
            assert_eq!(count, tc.expected);
        }
    }

    #[test]
    fn test_rotated_5_squares() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#.###\n",
                    ".##.#\n",
                    "##.##\n",
                    ".#.#.\n",
                    ".##.#\n",
                ).to_string(),
                expected: 5,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(true);
            assert_eq!(count, tc.expected);
        }
    }

    #[test]
    fn test_rotated_6_squares() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#..#..#\n",
                    ".......\n",
                    ".......\n",
                    "#..#..#\n",
                    ".......\n",
                    ".......\n",
                    "#..#..#\n",
                ).to_string(),
                expected: 6,
            },
            TestCase {
                data: concat!(
                    "..#....\n",
                    "....#..\n",
                    ".#....#\n",
                    "...#...\n",
                    "#....#.\n",
                    "..#....\n",
                    "....#..\n",
                ).to_string(),
                expected: 6,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(true);
            assert_eq!(count, tc.expected);
        }
    }

    #[test]
    fn test_rotated_196_squares() {
        let test_cases: [TestCase; _] = [
            TestCase {
                data: concat!(
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                    "#######\n",
                  ).to_string(),
                expected: 196,
            },
        ];

        for tc in test_cases {
            let forest = Forest::new(tc.data);
            let count = forest.count_squares(true);
            assert_eq!(count, tc.expected);
        }
    }
}
