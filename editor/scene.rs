use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct P(pub f32, pub f32);
impl Add for P {
    type Output = Self;
    fn add(self, p: Self) -> Self {
        Self(self.0 + p.0, self.1 + p.1)
    }
}
impl Sub for P {
    type Output = Self;
    fn sub(self, p: Self) -> Self {
        Self(self.0 - p.0, self.1 - p.1)
    }
}
impl Mul<f32> for P {
    type Output = Self;
    fn mul(self, n: f32) -> Self {
        Self(self.0 * n, self.1 * n)
    }
}
impl P {
    pub fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
}
pub const BLUE: u32 = 0x284e71;
pub const RED: u32 = 0xc55b39;

#[derive(Clone, PartialEq)]
pub struct Cell {
    pub pos: P,
    pub basket: bool,
    pub tip: P,
}
impl Cell {
    pub fn new(pos: P, basket: bool) -> Self {
        Self {
            pos,
            basket,
            tip: if basket { P(0., -92.) } else { P(0., -184.) },
        }
    }
    pub fn axon(&self) -> P {
        self.pos + P(0., 42.)
    }
}
#[derive(Clone, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub inhibitory: bool,
    pub bend: P,
}
#[derive(Clone, Default, PartialEq)]
pub struct Scene {
    pub cells: Vec<Cell>,
    pub edges: Vec<Edge>,
}
pub enum Shape {
    Line(Vec<P>),
    Quad(P, P, P),
    Solid(Vec<P>),
}
pub struct Ink(pub Shape, pub u32, pub f32);
pub fn disk(p: P, r: f32) -> Vec<P> {
    (0..32)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            p + P(a.cos(), a.sin()) * r
        })
        .collect()
}
impl Scene {
    pub fn demo() -> Self {
        let mut s = Self {
            cells: vec![
                Cell::new(P(-160., 55.), false),
                Cell::new(P(140., 5.), true),
            ],
            edges: vec![],
        };
        s.connect(0, 1, false);
        s.connect(1, 0, true);
        s.edges[0].bend = P(70., 190.);
        s.edges[1].bend = P(0., -80.);
        s
    }
    pub fn connect(&mut self, from: usize, to: usize, inhibitory: bool) {
        if from != to {
            self.edges.push(Edge {
                from,
                to,
                inhibitory,
                bend: P(0., 110.),
            })
        }
    }
    pub fn remove(&mut self, i: usize) {
        self.cells.remove(i);
        self.edges.retain(|e| e.from != i && e.to != i);
        for e in &mut self.edges {
            if e.from > i {
                e.from -= 1
            }
            if e.to > i {
                e.to -= 1
            }
        }
    }
    pub fn middle(&self, e: &Edge) -> P {
        (self.cells[e.from].axon() + self.cells[e.to].pos) * 0.5
    }
    pub fn ink(&self) -> Vec<Ink> {
        use Shape::*;
        let mut out = vec![];
        for e in &self.edges {
            let a = self.cells[e.from].axon();
            let b = self.cells[e.to].pos;
            let ctrl = self.middle(e) + e.bend;
            let delta = if (b - ctrl).len() > 0.01 {
                b - ctrl
            } else {
                b - a
            };
            let dir = if delta.len() > 0.01 {
                delta * (1. / delta.len())
            } else {
                P(1., 0.)
            };
            let end = b - dir * 19.;
            let wing = P(-dir.1, dir.0) * 6.;
            let color = if e.inhibitory { RED } else { BLUE };
            out.push(Ink(Quad(a, ctrl + (b - end) * 0.5, end), color, 2.4));
            let mark = if e.inhibitory {
                Line(vec![end - wing, end + wing])
            } else {
                Solid(vec![end, end - dir * 13. + wing, end - dir * 13. - wing])
            };
            out.push(Ink(mark, color, 3.));
        }
        for c in &self.cells {
            let p = c.pos;
            let t = c.tip;
            let color = if c.basket { RED } else { BLUE };
            out.push(Ink(Line(vec![p, c.axon()]), color, 2.5));
            out.push(Ink(Line(vec![p, p + t * 0.72]), color, 3.5));
            for side in [-1., 1.] {
                let x = |v| P(side * v, 0.);
                for (level, spread) in [(0.33, 46.), (0.52, 60.), (0.72, 47.)] {
                    let start = p + t * level;
                    let tip = p + t * (level + 0.20) + x(spread);
                    out.push(Ink(Quad(start, start + x(spread * 0.6), tip), color, 2.5));
                    out.push(Ink(
                        Quad(tip, tip + x(8.), tip + x(24.) + P(0., -12.)),
                        color,
                        1.8,
                    ));
                    out.push(Ink(Line(vec![tip, tip + x(3.) + P(0., -20.)]), color, 1.8));
                }
                let base = p + x(42.) + P(37. * side, 54.);
                out.push(Ink(Quad(p, p + x(26.) + P(0., 47.), base), color, 2.6));
                out.push(Ink(
                    Line(vec![p + x(32.75) + P(0., 37.), p + x(49.) + P(0., 70.)]),
                    color,
                    2.,
                ));
            }
            out.push(Ink(Line(vec![p + t * 0.72, p + t]), color, 2.5));
            out.push(Ink(
                Solid(if c.basket {
                    disk(p, 15.)
                } else {
                    vec![p + P(0., -19.), p + P(-16., 12.), p + P(16., 12.)]
                }),
                color,
                0.,
            ));
        }
        out
    }
    pub fn svg(&self) -> String {
        use Shape::*;
        let mut lo = P(f32::INFINITY, f32::INFINITY);
        let mut hi = P(f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut body = String::new();
        for Ink(shape, color, width) in self.ink() {
            let coord = |p: P| format!("{:.3} {:.3}", p.0, p.1);
            let solid = matches!(shape, Solid(_));
            let pts = match &shape {
                Line(v) | Solid(v) => v.clone(),
                Quad(a, b, c) => vec![*a, *b, *c],
            };
            for p in &pts {
                lo = P(lo.0.min(p.0), lo.1.min(p.1));
                hi = P(hi.0.max(p.0), hi.1.max(p.1))
            }
            let d = match shape {
                Quad(a, b, c) => format!("M{} Q{} {}", coord(a), coord(b), coord(c)),
                _ => format!(
                    "M{}{}",
                    pts.into_iter().map(coord).collect::<Vec<_>>().join(" L"),
                    if solid { " Z" } else { "" }
                ),
            };
            let style = if solid {
                format!("fill=\"#{color:06x}\"")
            } else {
                format!("fill=\"none\" stroke=\"#{color:06x}\" stroke-width=\"{width}\"")
            };
            body.push_str(&format!("<path d=\"{d}\" {style}/>\n"));
        }
        if body.is_empty() {
            lo = P(0., 0.);
            hi = P(100., 100.)
        }
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" stroke-linejoin=\"round\">\n{body}</svg>",
            lo.0 - 20.,
            lo.1 - 20.,
            hi.0 - lo.0 + 40.,
            hi.1 - lo.1 + 40.
        )
    }
}
