pub mod survey;
use std::collections::HashSet;
#[derive(Debug, PartialEq)]
pub struct Trip {
    pub end: (i32, i32),
    pub repeat: Option<(i32, i32)>,
}
pub fn walk(script: &str) -> Result<Trip, &'static str> {
    let mut pos = (0, 0);
    let (mut dx, mut dy) = (0, 1);
    let mut seen = HashSet::from([pos]);
    let mut repeat = None;
    let mut left = 1_000_000u32;
    for token in script.split(',') {
        let mut chars = token.trim().chars();
        (dx, dy) = match chars.next() {
            Some('L') => (-dy, dx),
            Some('R') => (dy, -dx),
            _ => return Err("expected L or R"),
        };
        let n = chars
            .as_str()
            .parse::<u32>()
            .map_err(|_| "invalid distance")?;
        left = left.checked_sub(n).ok_or("route too long")?;
        for _ in 0..n {
            pos.0 += dx;
            pos.1 += dy;
            if repeat.is_none() && !seen.insert(pos) {
                repeat = Some(pos);
            }
        }
    }
    Ok(Trip { end: pos, repeat })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossing() {
        assert_eq!(
            walk("R8,R4,R4,R8").unwrap(),
            Trip {
                end: (4, 4),
                repeat: Some((4, 0))
            }
        );
    }
    #[test]
    fn looped() {
        assert_eq!(walk("L1,L1,L1,L1").unwrap().repeat, Some((0, 0)));
    }
    #[test]
    fn invalid() {
        for s in ["", "L-1", "R2,", "X0", "L1000001"] {
            assert!(walk(s).is_err());
        }
    }
}
