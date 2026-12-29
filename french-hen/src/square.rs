#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl Point {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Square {
    pub corners: [Point; 4],
}

impl Square {
    pub fn new(origin: Point, length: usize) -> Self {
            Self {
                corners: [
                    origin,
                    Point::new(origin.x + length, origin.y),
                    Point::new(origin.x + length, origin.y + length),
                    Point::new(origin.x, origin.y + length),
                ]
            }
    }

    pub fn rotate(&self, rotation: (usize, usize)) -> Result<Self, &'static str> {
        let mut corners: [Point; 4] = [Default::default(); 4];
        corners[0] = self.corners[0];
        corners[1] = Point::new(corners[0].x + rotation.0, corners[0].y + rotation.1);
        if corners[1].x < rotation.1 {
            return Err("Cannot rotate further");
        }

        corners[2] = Point::new(corners[1].x - rotation.1, corners[1].y + rotation.0);
        if corners[2].x < rotation.0 || corners[2].y < rotation.1 {
            return Err("Cannot rotate further");
        }

        corners[3] = Point::new(corners[2].x - rotation.0, corners[2].y - rotation.1);

        Ok( Self { corners } )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new() {
        let s = Square::new(Point::new(5, 5), 4);
        assert_eq!(s.corners[0], Point::new(5, 5));
        assert_eq!(s.corners[1], Point::new(9, 5));
        assert_eq!(s.corners[2], Point::new(9, 9));
        assert_eq!(s.corners[3], Point::new(5, 9));
    }

    #[test]
    fn rotate_fail() {
        let s = Square::new(Point::new(0, 0), 4);
        let s1 = s.rotate((3, 1));
        assert_eq!(s1, Err("Cannot rotate further"));
    }

    #[test]
    fn rotate_cw() {
        let s = Square::new(Point::new(5, 5), 4);

        let s1 = s.rotate((3, 1)).unwrap();
        assert_eq!(s1.corners[0], Point::new(5, 5));
        assert_eq!(s1.corners[1], Point::new(8, 6));
        assert_eq!(s1.corners[2], Point::new(7, 9));
        assert_eq!(s1.corners[3], Point::new(4, 8));

        let s2 = s.rotate((2, 2)).unwrap();
        assert_eq!(s2.corners[0], Point::new(5, 5));
        assert_eq!(s2.corners[1], Point::new(7, 7));
        assert_eq!(s2.corners[2], Point::new(5, 9));
        assert_eq!(s2.corners[3], Point::new(3, 7));

        let s3 = s.rotate((1, 3)).unwrap();
        assert_eq!(s3.corners[0], Point::new(5, 5));
        assert_eq!(s3.corners[1], Point::new(6, 8));
        assert_eq!(s3.corners[2], Point::new(3, 9));
        assert_eq!(s3.corners[3], Point::new(2, 6));
    }

    #[test]
    fn rotate_cw2() {
        let s = Square::new(Point::new(1, 0), 4);

        assert_eq!(s.corners[0], Point::new(1, 0));
        assert_eq!(s.corners[1], Point::new(5, 0));
        assert_eq!(s.corners[2], Point::new(5, 4));
        assert_eq!(s.corners[3], Point::new(1, 4));

        let s1 = s.rotate((3, 1)).unwrap();
        assert_eq!(s1.corners[0], Point::new(1, 0));
        assert_eq!(s1.corners[1], Point::new(4, 1));
        assert_eq!(s1.corners[2], Point::new(3, 4));
        assert_eq!(s1.corners[3], Point::new(0, 3));
    }

    #[test]
    fn rotate_cw3() {
        let s = Square::new(Point::new(2, 0), 4);

        assert_eq!(s.corners[0], Point::new(2, 0));
        assert_eq!(s.corners[1], Point::new(6, 0));
        assert_eq!(s.corners[2], Point::new(6, 4));
        assert_eq!(s.corners[3], Point::new(2, 4));

        let s1 = s.rotate((2, 2)).unwrap();
        assert_eq!(s1.corners[0], Point::new(2, 0));
        assert_eq!(s1.corners[1], Point::new(4, 2));
        assert_eq!(s1.corners[2], Point::new(2, 4));
        assert_eq!(s1.corners[3], Point::new(0, 2));
    }
}

