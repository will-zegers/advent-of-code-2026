pub struct Forest {
    pub data: String,
    pub dim: usize,
}

impl Forest {
    pub fn new(mut data: String) -> Self {
        data = data.replace('\n', "");
        let dim = f64::sqrt(data.len() as f64) as usize;

        Self {
            data,
            dim,
        }
    }

    pub fn at(&self, i: usize, j: usize) -> char {
        assert!(i < self.dim && j < self.dim);

        self.data.chars().nth(self.dim * i + j).unwrap()
    }

    pub fn count_squares(&self) -> usize {
        let mut count = 0;
        for i in 0 .. self.dim - 1 {
            for j in 0 .. self.dim - 1 {
                count += self.check_for_squares(i, j);
            }
        }

        count
    }

    fn check_for_squares(&self, row: usize, column: usize) -> usize {
        let mut count = 0;
        if self.at(row, column) != '#' { return count; }

        for j in column + 1 .. self.dim {
            let span = j - column;
            if row + span >= self.dim {continue;}

            if self.at(row, j) == '#'{
                if self.at(row+span, column) == '#' && self.at(row+span, column+span) == '#' {
                    count += 1;
                }
            }
        }

        count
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
            let count = forest.count_squares();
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
            let count = forest.count_squares();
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
            let count = forest.count_squares();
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
            let count = forest.count_squares();
            assert_eq!(count, tc.expected);
        }
    }
}
