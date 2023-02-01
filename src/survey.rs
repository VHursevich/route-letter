//! Work in segments so million-block streets cost as much space as short ones.

pub type Point = (i64, i64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Leg {
    pub from: Point,
    pub to: Point,
    pub bearing: char,
    pub departed: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Visit {
    pub point: Point,
    pub first: i64,
    pub again: i64,
}

#[derive(Debug)]
pub struct Survey {
    pub legs: Vec<Leg>,
    pub first_return: Option<Visit>,
    pub travelled: i64,
    pub end: Point,
}

pub fn distance(a: Point, b: Point) -> i64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn between(x: i64, a: i64, b: i64) -> bool {
    a.min(b) <= x && x <= a.max(b)
}

impl Leg {
    /// Orient the axes so the new leg increases or decreases along x.
    /// Ignore only the departure cell. A reversal can return to the
    /// preceding block in a single step.
    fn revisit(&self, older: &Leg) -> Option<Visit> {
        if self.from == self.to {
            return None;
        }
        let horizontal = self.from.1 == self.to.1;
        let axes = |(x, y)| if horizontal { (x, y) } else { (y, x) };
        let ((start, y), (end, _)) = (axes(self.from), axes(self.to));
        let ((a, b), (c, d)) = (axes(older.from), axes(older.to));
        let first = start + (end - start).signum();
        let x = if b == d {
            if y != b {
                return None;
            }
            // Intersect closed integer intervals, then take the first
            // common block *along the walk*, not the smaller coordinate.
            let low = first.min(end).max(a.min(c));
            let high = first.max(end).min(a.max(c));
            if low > high {
                return None;
            }
            if start < end {
                low
            } else {
                high
            }
        } else {
            if !between(y, b, d) || !between(a, first, end) {
                return None;
            }
            a
        };
        let point = axes((x, y));
        Some(Visit {
            point,
            first: older.departed + distance(older.from, point),
            again: self.departed + distance(self.from, point),
        })
    }
}

pub fn survey(input: &str) -> Result<Survey, String> {
    let mut legs = vec![];
    let mut first_return = None;
    let mut travelled = 0i64;
    let mut end = (0, 0);
    let directions = [(0, 1, 'N'), (1, 0, 'E'), (0, -1, 'S'), (-1, 0, 'W')];
    let mut heading = 0;
    for (i, word) in input.split(',').enumerate() {
        if i >= 4096 {
            return Err("at most 4096 turns".into());
        }
        let bad = || format!("turn {}: expected L or R then digits", i + 1);
        let mut token = word.trim().chars();
        heading = (heading
            + match token.next() {
                Some('L') => 3,
                Some('R') => 1,
                _ => return Err(bad()),
            })
            % 4;
        let amount = token.as_str();
        if !amount.bytes().all(|c| c.is_ascii_digit()) {
            return Err(bad());
        }
        let n = amount.parse::<i64>().map_err(|_| bad())?;
        let total = travelled
            .checked_add(n)
            .filter(|v| *v <= 1_000_000_000_000_000)
            .ok_or("route exceeds 10^15 blocks")?;
        let (dx, dy, bearing) = directions[heading];
        let to = (end.0 + dx * n, end.1 + dy * n);
        let leg = Leg {
            from: end,
            to,
            bearing,
            departed: travelled,
        };
        if first_return.is_none() {
            first_return = legs
                .iter()
                .filter_map(|prev| leg.revisit(prev))
                .min_by_key(|v| (v.again, v.first));
        }
        legs.push(leg);
        travelled = total;
        end = to;
    }
    Ok(Survey {
        legs,
        first_return,
        travelled,
        end,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn overlap_facing_west() {
        let v = survey("R8,R0,R8").unwrap().first_return.unwrap();
        assert_eq!(
            v,
            Visit {
                point: (7, 0),
                first: 7,
                again: 9
            }
        );
    }

    #[test]
    fn returning_to_the_origin_counts() {
        let v = survey("R2,L2,L2,L2").unwrap().first_return.unwrap();
        assert_eq!(
            v,
            Visit {
                point: (0, 0),
                first: 0,
                again: 8
            }
        );
    }

    #[test]
    fn distance_is_not_a_memory_bound() {
        let s = survey("L9999999999999,R4,R2,R5").unwrap();
        assert_eq!(s.first_return.unwrap().point, (-9999999999997, 0));
        assert_eq!(s.legs.len(), 4);
    }

    #[test]
    fn turn_in_place() {
        let s = survey("R0,L0,L0,R1").unwrap();
        assert_eq!(s.end, (0, 1));
        assert_eq!(s.first_return, None);
    }

    #[test]
    fn compare_to_walking_every_block() {
        // Every five-token route with a choice of left/right and 0,1,2.
        for mut code in 0..6usize.pow(5) {
            let mut turns = vec![];
            let mut visits = HashMap::from([((0, 0), 0)]);
            let mut point = (0, 0);
            let mut direction = (0, 1);
            let mut when = 0;
            let mut repeat = None;
            for _ in 0..5 {
                let left = code % 2 == 0;
                let n = (code % 6) / 2;
                code /= 6;
                turns.push(format!("{}{n}", if left { "L" } else { "R" }));
                let (x, y) = direction;
                direction = if left { (-y, x) } else { (y, -x) };
                for _ in 0..n {
                    point = (point.0 + direction.0, point.1 + direction.1);
                    when += 1;
                    if repeat.is_none() {
                        if let Some(first) = visits.insert(point, when) {
                            repeat = Some(Visit {
                                point,
                                first,
                                again: when,
                            });
                        }
                    }
                }
            }
            let script = turns.join(",");
            let output = survey(&script).unwrap();
            assert_eq!(output.first_return, repeat, "{script}");
            assert_eq!(output.end, point);
            assert_eq!(output.travelled, when);
        }
    }

    #[test]
    fn bounds() {
        for value in [
            "R+2",
            "L1,R",
            "L-1",
            "R1000000000000000,L1",
            "L90000000000000000000",
            "L²",
        ] {
            assert!(survey(value).is_err());
        }
        assert!(survey(&vec!["R0"; 4097].join(",")).is_err());
    }
}
