use route_letter::survey::{distance, Point, Survey};
use std::fmt::Write;

pub fn notes(s: &Survey) -> String {
    let (x, y) = s.end;
    let mut text = format!(
        "{} blocks, finish ({x}, {y}), {} blocks from home\n",
        s.travelled,
        distance((0, 0), s.end)
    );
    if let Some(v) = s.first_return {
        writeln!(
            text,
            "first return ({}, {}) at step {}, first seen at {}, loop {} blocks",
            v.point.0,
            v.point.1,
            v.again,
            v.first,
            v.again - v.first
        )
        .unwrap();
    } else {
        text.push_str("no repeated block\n")
    }
    text
}

pub fn legs(s: &Survey) -> String {
    let mut out = String::from("leg\tface\tblocks\tx\ty\tarrive\n");
    for (i, leg) in s.legs.iter().enumerate() {
        let n = distance(leg.from, leg.to);
        writeln!(
            out,
            "{}\t{}\t{n}\t{}\t{}\t{}",
            i + 1,
            leg.bearing,
            leg.to.0,
            leg.to.1,
            leg.departed + n
        )
        .unwrap();
    }
    out
}

pub fn map(s: &Survey) -> String {
    let (mut left, mut right, mut bottom, mut top) = (0, 0, 0, 0);
    for leg in &s.legs {
        left = left.min(leg.to.0);
        right = right.max(leg.to.0);
        bottom = bottom.min(leg.to.1);
        top = top.max(leg.to.1);
    }
    let scale = (650.0 / (right - left).max(1) as f64).min(350.0 / (top - bottom).max(1) as f64);
    let xy = |(x, y): Point| {
        let dx = (x - left) as f64 - (right - left) as f64 / 2.0;
        let dy = (y - bottom) as f64 - (top - bottom) as f64 / 2.0;
        (360.0 + scale * dx, 210.0 - scale * dy)
    };
    let (sx, sy) = xy((0, 0));
    // Keep visual grid density bounded regardless of block count.
    let mut unit = 1i64;
    while unit as f64 * scale < 17.0 {
        unit *= 10;
    }
    let cell = unit as f64 * scale;
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 720 460" role="img">
<title>{}</title>
<defs><pattern id="grid" x="{sx:.3}" y="{sy:.3}" width="{cell:.3}" height="{cell:.3}" patternUnits="userSpaceOnUse"><path d="M0 {cell:.3}V0H{cell:.3}" stroke="#c1cccd" fill="none"/></pattern></defs>
<rect width="720" height="460" fill="#faf8ef"/>
<rect width="720" height="420" fill="url(#grid)"/>
<g fill="none" stroke-width="5" stroke-linecap="round" stroke-linejoin="round">
<polyline stroke="#284c62" points="{sx:.3},{sy:.3}"##,
        notes(s).trim()
    );
    for leg in &s.legs {
        let (x, y) = xy(leg.to);
        write!(out, " {x:.3},{y:.3}").unwrap();
    }
    out.push_str("\"/>\n");
    if let Some(visit) = s.first_return {
        let (x, y) = xy(visit.point);
        write!(out, r##"<polyline stroke="#bf4a1f" points="{x:.3},{y:.3}"##).unwrap();
        for leg in &s.legs {
            if leg.departed > visit.first && leg.departed < visit.again {
                let (u, v) = xy(leg.from);
                write!(out, " {u:.3},{v:.3}").unwrap();
            }
        }
        writeln!(
            out,
            r##" {x:.3},{y:.3}"/><circle stroke="#bf4a1f" cx="{x:.3}" cy="{y:.3}" r="14"/>"##
        )
        .unwrap();
    }
    let (x, y) = xy(s.end);
    writeln!(out,r##"</g>
<circle cx="{sx:.3}" cy="{sy:.3}" fill="white" r="8" stroke="#284c62" stroke-width="3"/>
<rect x="{:.3}" y="{:.3}" width="10" height="10" fill="#192b3a"/>
<text font-family="monospace" font-size="16" fill="#192b3a" x="20" y="446">N ↑    grid step: {unit}    ○ start    ■ finish</text></svg>"##,x-5.0,y-5.0).unwrap();
    out
}
