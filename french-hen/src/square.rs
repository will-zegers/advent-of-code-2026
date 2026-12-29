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
            ],
        }
    }

    pub fn rotate_cw(&self, vector: (usize, usize)) -> Result<Self, &str> {
        if (self.corners[3].x <= 0) {
            return Err("Square cannot be rotated");
        }

        let mut corners: [Point; 4] = [Default::default(); 4];
        corners[0] = self.corners[0];
        corners[1] = Point::new(corners[0].x + vector.0, corners[0].y + vector.1);
        corners[2] = Point::new(corners[1].x - vector.1, corners[1].y + vector.0);
        corners[3] = Point::new(corners[2].x - vector.0, corners[2].y - vector.1);

        Ok(Self {
            corners,
        })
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
    fn rotate_cw() {
        let s = Square::new(Point::new(5, 5), 4);

        let s1 = s.rotate_cw((3,1)).unwrap();
        assert_eq!(s1.corners[0], Point::new(5, 5));
        assert_eq!(s1.corners[1], Point::new(8, 6));
        assert_eq!(s1.corners[2], Point::new(7, 9));
        assert_eq!(s1.corners[3], Point::new(4, 8));

        let s2 = s.rotate_cw((2,2)).unwrap();
        assert_eq!(s2.corners[0], Point::new(5, 5));
        assert_eq!(s2.corners[1], Point::new(7, 7));
        assert_eq!(s2.corners[2], Point::new(5, 9));
        assert_eq!(s2.corners[3], Point::new(3, 7));

        let s3 = s.rotate_cw((1,3)).unwrap();
        assert_eq!(s3.corners[0], Point::new(5, 5));
        assert_eq!(s3.corners[1], Point::new(6, 8));
        assert_eq!(s3.corners[2], Point::new(3, 9));
        assert_eq!(s3.corners[3], Point::new(2, 6));
    }
}

