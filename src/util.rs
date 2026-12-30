use rand::random;
use crate::very_crucial_NOT_utilities::Point;

pub fn generate_foci(focus_count: i32) -> Vec<Point> {
    let mut foci: Vec<Point> = Vec::new();

    for _ in 0..focus_count {
        foci.push(Point::random())
    }
    
    foci
}