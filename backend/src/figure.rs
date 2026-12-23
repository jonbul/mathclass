//! Figures: small JSON descriptions of a drawing sent with geometry questions and lessons
//! (`docs/API.md`, "Figures"). Sizes are drawing proportions; the text written on the drawing is
//! in `labels` (already formatted, language-neutral).

use crate::l10n::L10n;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Labels = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Highlight {
    Area,
    Perimeter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AngleKind {
    Straight,
    Point,
    Triangle,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    Opposite,
    Adjacent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Figure {
    Rect {
        w: i64,
        h: i64,
        #[serde(default)]
        equal_sides: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight: Option<Highlight>,
        labels: Labels,
        /// The side that is a wall, not a fence (cycle 30, additive).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wall: Option<Side>,
    },
    Triangle {
        /// A, B, C; A = (0,0), B on y = 0, C above.
        points: [[f64; 2]; 3],
        right_angle: Option<String>,
        #[serde(default)]
        height: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight: Option<Highlight>,
        labels: Labels,
        /// Angle labels by vertex (`"A"` → `"35°"`, `"θ"`, `"x"`); since cycle 13.
        #[serde(default, skip_serializing_if = "Labels::is_empty")]
        angles: Labels,
        /// Write the vertex letters A, B, C (and D of `exterior`) on the drawing (cycle 37).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        names: bool,
        /// Sides (`"AB"`, `"BC"`, `"CA"`) drawn with an equal-length tick mark (cycle 37).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        equal_sides: Vec<String>,
        /// An exterior angle: side AB extended beyond `at` to a point D (cycle 37).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        exterior: Option<Exterior>,
    },
    Circle {
        r: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight: Option<Highlight>,
        labels: Labels,
    },
    Angles {
        kind: AngleKind,
        known: Vec<i64>,
        unknown: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        position: Option<Position>,
    },
    Cuboid {
        l: i64,
        w: i64,
        h: i64,
        labels: Labels,
    },
    Lshape {
        w: i64,
        h: i64,
        cut_w: i64,
        cut_h: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight: Option<Highlight>,
        labels: Labels,
    },
    /// A coordinate grid with an optional polynomial curve, points and tangent (cycle 13).
    Graph {
        x_range: [i64; 2],
        y_range: [i64; 2],
        x_step: i64,
        y_step: i64,
        /// y = poly[0] + poly[1]·x + poly[2]·x² + poly[3]·x³.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        poly: Option<Vec<f64>>,
        #[serde(default)]
        points: Vec<GraphPoint>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tangent_at: Option<f64>,
        /// Mirror lines x = k / y = k (cycle 26, additive).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lines: Vec<GraphLine>,
        /// Closed shapes through labelled points (cycle 26, additive).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        polygons: Vec<GraphPolygon>,
        /// Circles (cycle 27, additive).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        circles: Vec<GraphCircle>,
        /// Arrows (cycle 27, additive).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        vectors: Vec<GraphVector>,
        /// Sampled curves (cycle 28, additive).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        curves: Vec<GraphCurve>,
        /// Shaded regions (cycle 29, additive).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        areas: Vec<GraphArea>,
        /// Borders of half-planes, solid or dashed (cycle 49, additive).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        borders: Vec<GraphBorder>,
    },
    /// Two to four small `graph`s named A, B, C, D in order (cycle 48).
    Graphs { graphs: Vec<Figure> },
    /// A bar chart, or a pictogram when `glyph` is set (cycle 24). Values are never printed.
    BarChart {
        categories: Vec<String>,
        values: Vec<i64>,
        axis_max: i64,
        axis_step: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        glyph: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        glyph_value: Option<i64>,
        /// Spoken/readable name of each category, same order as `categories` (additive,
        /// optional; since cycle 24b).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        category_names: Vec<L10n>,
    },
    /// A two-column frequency table (cycle 24).
    Table {
        categories: Vec<String>,
        values: Vec<i64>,
        /// As on `bar_chart` (since cycle 24b).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        category_names: Vec<L10n>,
    },
    /// Ruffini's table (cycle 46): the number on the left and three rows of cells (coefficients,
    /// products, sums) of the same length; an empty cell is `""`, the asked one `"?"`.
    Ruffini { root: i64, rows: Vec<Vec<String>> },
    /// A pie chart or a spinner (cycle 24): sectors clockwise from 12 o'clock.
    PieChart {
        sectors: Vec<Sector>,
        #[serde(default)]
        spinner: bool,
    },
    /// An analogue 12-hour clock (cycle 26): hour 1–12, minute 0–59; no digital time.
    Clock { hour: i64, minute: i64 },
    /// Euro coins and notes in cents, largest first (cycle 26); the total is never printed.
    Coins { items: Vec<i64> },
    /// A Venn diagram (cycle 30): 2–3 circles in the universal set; `regions` = the text of
    /// each region keyed by the circles it is inside (`"AB"`, `""` = outside them all), the
    /// asked region `"?"`; `shaded` = region keys to fill.
    Venn {
        sets: Vec<String>,
        #[serde(default)]
        regions: Labels,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        shaded: Vec<String>,
    },
}

/// The exterior angle of a `triangle` (cycle 37): side AB is extended beyond vertex `at`
/// (always `"B"`) to a point D, and the angle between BD and BC is marked with `label`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exterior {
    pub at: String,
    pub label: String,
}

/// A side of a rectangle (cycle 30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// The region keys of a Venn diagram of `sets` (every subset of the names, in order, `""`
/// first).
pub fn venn_regions(sets: &[String]) -> Vec<String> {
    let n = sets.len();
    (0..1usize << n)
        .map(|mask| {
            (0..n)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| sets[i].as_str())
                .collect::<String>()
        })
        .collect()
}

/// Values (in cents) of the euro coins and notes a `coins` figure may show.
#[cfg_attr(not(test), allow(dead_code))]
pub const EURO_ITEMS: [i64; 12] = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    /// The line x = `at`.
    Vertical,
    /// The line y = `at`.
    Horizontal,
    /// The line y = `slope`·x + `at` (cycle 48: oblique asymptotes).
    Oblique,
}

/// A straight line across a graph window (cycle 26).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphLine {
    pub kind: LineKind,
    pub at: i64,
    pub label: String,
    /// Only on `oblique` lines (cycle 48).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slope: Option<i64>,
}

/// A closed outline through its points, in order (cycle 26).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphPolygon {
    pub points: Vec<GraphPoint>,
}

/// A circle on a graph (cycle 27): centre (`cx`, `cy`), radius `r`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphCircle {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
}

/// An arrow on a graph (cycle 27), from `from` to `to` (`[x, y]`), with an optional label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphVector {
    pub from: [f64; 2],
    pub to: [f64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// A curve on a graph (cycle 28): a polyline through `points` (`[x, y]`, x increasing).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphCurve {
    pub points: Vec<[f64; 2]>,
}

/// A shaded region on a graph (cycle 29): the closed polygon through `points`, between the
/// x-limits `from` and `to`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphArea {
    pub from: f64,
    pub to: f64,
    pub points: Vec<[f64; 2]>,
}

/// The straight border of a half-plane on a graph (cycle 49), from edge to edge of the window;
/// `dashed` = the border is not part of the solutions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphBorder {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub dashed: bool,
}

/// One pie-chart sector: its label, its angle in whole degrees and an optional printed text
/// (never on the asked sector).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sector {
    pub label: String,
    pub angle: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Spoken/readable name of the sector's label, e.g. "apple" (additive, optional; absent for
    /// numbers; since cycle 24b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<L10n>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphPoint {
    pub x: f64,
    pub y: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Labels from `(key, text)` pairs.
pub fn labels<const N: usize>(pairs: [(&str, String); N]) -> Labels {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

impl Figure {
    pub fn label(&self, key: &str) -> Option<&str> {
        let l = match self {
            Figure::Rect { labels, .. }
            | Figure::Triangle { labels, .. }
            | Figure::Circle { labels, .. }
            | Figure::Cuboid { labels, .. }
            | Figure::Lshape { labels, .. } => labels,
            Figure::Angles { .. }
            | Figure::Graph { .. }
            | Figure::Graphs { .. }
            | Figure::BarChart { .. }
            | Figure::Table { .. }
            | Figure::Ruffini { .. }
            | Figure::PieChart { .. }
            | Figure::Clock { .. }
            | Figure::Coins { .. }
            | Figure::Venn { .. } => return None,
        };
        l.get(key).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn serializes_the_documented_shapes() {
        let r = Figure::Rect {
            w: 8,
            h: 5,
            equal_sides: false,
            highlight: Some(Highlight::Perimeter),
            labels: labels([("w", "8 cm".into()), ("h", "5 cm".into())]),
            wall: None,
        };
        assert_eq!(
            serde_json::to_value(&r).unwrap(),
            json!({"type":"rect","w":8,"h":5,"equal_sides":false,"highlight":"perimeter",
                   "labels":{"w":"8 cm","h":"5 cm"}})
        );
        let a = Figure::Angles {
            kind: AngleKind::Straight,
            known: vec![130],
            unknown: "x".into(),
            position: None,
        };
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            json!({"type":"angles","kind":"straight","known":[130],"unknown":"x"})
        );
        let v = Figure::Angles {
            kind: AngleKind::Vertical,
            known: vec![65],
            unknown: "x".into(),
            position: Some(Position::Adjacent),
        };
        assert_eq!(serde_json::to_value(&v).unwrap()["position"], "adjacent");
        let t = Figure::Triangle {
            points: [[0.0, 0.0], [8.0, 0.0], [3.0, 4.0]],
            right_angle: None,
            height: true,
            highlight: Some(Highlight::Area),
            labels: labels([("AB", "8 cm".into()), ("h", "4 cm".into())]),
            angles: Labels::new(),
            names: false,
            equal_sides: Vec::new(),
            exterior: None,
        };
        let tv = serde_json::to_value(&t).unwrap();
        assert_eq!(tv["type"], "triangle");
        assert_eq!(tv["points"], json!([[0.0, 0.0], [8.0, 0.0], [3.0, 4.0]]));
        assert_eq!(tv["right_angle"], json!(null));
        // Old figures do not gain the cycle 13 field.
        assert!(tv.get("angles").is_none());
        let l = Figure::Lshape {
            w: 10,
            h: 8,
            cut_w: 4,
            cut_h: 3,
            highlight: None,
            labels: labels([("bottom", "10 cm".into())]),
        };
        let lv = serde_json::to_value(&l).unwrap();
        assert_eq!(lv["type"], "lshape");
        assert!(lv.get("highlight").is_none());
        for f in [r, a, v, t, l] {
            let back: Figure = serde_json::from_value(serde_json::to_value(&f).unwrap()).unwrap();
            assert_eq!(back, f);
        }
        let rt = Figure::Triangle {
            points: [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0]],
            right_angle: Some("B".into()),
            height: false,
            highlight: None,
            labels: labels([
                ("AB", "4 cm".into()),
                ("BC", "3 cm".into()),
                ("CA", "5 cm".into()),
            ]),
            angles: labels([("A", "θ".into())]),
            names: false,
            equal_sides: Vec::new(),
            exterior: None,
        };
        assert_eq!(
            serde_json::to_value(&rt).unwrap(),
            json!({"type":"triangle","points":[[0.0,0.0],[4.0,0.0],[4.0,3.0]],"right_angle":"B",
                   "height":false,"labels":{"AB":"4 cm","BC":"3 cm","CA":"5 cm"},
                   "angles":{"A":"θ"}})
        );
        // Cycle 37: vertex names, equal-side ticks and an exterior angle (additive, absent on
        // the older triangles above).
        let ext = Figure::Triangle {
            points: [[0.0, 0.0], [10.0, 0.0], [4.2, 5.1]],
            right_angle: None,
            height: false,
            highlight: None,
            labels: Labels::new(),
            angles: labels([("A", "50°".into()), ("C", "60°".into())]),
            names: true,
            equal_sides: vec!["BC".into(), "CA".into()],
            exterior: Some(Exterior {
                at: "B".into(),
                label: "?".into(),
            }),
        };
        let ev = serde_json::to_value(&ext).unwrap();
        assert_eq!(
            ev,
            json!({"type":"triangle","points":[[0.0,0.0],[10.0,0.0],[4.2,5.1]],
                   "right_angle":null,"height":false,"labels":{},
                   "angles":{"A":"50°","C":"60°"},"names":true,
                   "equal_sides":["BC","CA"],"exterior":{"at":"B","label":"?"}})
        );
        assert_eq!(serde_json::from_value::<Figure>(ev).unwrap(), ext);
        for old in [&tv, &serde_json::to_value(&rt).unwrap()] {
            for k in ["names", "equal_sides", "exterior"] {
                assert!(old.get(k).is_none(), "{k}");
            }
        }
        // An old stored triangle (without the new fields) still reads.
        let back: Figure = serde_json::from_value(json!({"type":"triangle",
            "points":[[0,0],[4,0],[4,3]],"right_angle":"B","labels":{}}))
        .unwrap();
        assert!(matches!(
            back,
            Figure::Triangle {
                names: false,
                exterior: None,
                ..
            }
        ));
        let g = Figure::Graph {
            x_range: [-2, 6],
            y_range: [-2, 8],
            x_step: 1,
            y_step: 2,
            poly: Some(vec![3.0, -4.0, 1.0]),
            points: vec![GraphPoint {
                x: 3.0,
                y: 0.0,
                label: Some("(3, 0)".into()),
            }],
            tangent_at: Some(3.0),
            lines: vec![],
            polygons: vec![],
            circles: vec![],
            vectors: vec![],
            curves: vec![],
            areas: vec![],
            borders: vec![],
        };
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            json!({"type":"graph","x_range":[-2,6],"y_range":[-2,8],"x_step":1,"y_step":2,
                   "poly":[3.0,-4.0,1.0],"points":[{"x":3.0,"y":0.0,"label":"(3, 0)"}],
                   "tangent_at":3.0})
        );
        let bare = Figure::Graph {
            x_range: [-1, 1],
            y_range: [-1, 1],
            x_step: 1,
            y_step: 1,
            poly: None,
            points: vec![GraphPoint {
                x: 0.0,
                y: 0.0,
                label: None,
            }],
            tangent_at: None,
            lines: vec![],
            polygons: vec![],
            circles: vec![],
            vectors: vec![],
            curves: vec![],
            areas: vec![],
            borders: vec![],
        };
        let bv = serde_json::to_value(&bare).unwrap();
        assert!(bv.get("poly").is_none() && bv.get("tangent_at").is_none());
        assert!(bv["points"][0].get("label").is_none());
        for f in [rt, g, bare] {
            let back: Figure = serde_json::from_value(serde_json::to_value(&f).unwrap()).unwrap();
            assert_eq!(back, f);
        }
        let c: Figure = serde_json::from_value(json!({"type":"cuboid","l":6,"w":4,"h":3,
            "labels":{"l":"6 cm"}}))
        .unwrap();
        assert_eq!(c.label("l"), Some("6 cm"));
        assert_eq!(c.label("w"), None);
    }

    /// Cycle 30: the Venn figure and the rectangle's optional wall.
    #[test]
    fn cycle_30_figures_serialize_as_documented() {
        let v = Figure::Venn {
            sets: vec!["A".into(), "B".into()],
            regions: labels([
                ("A", "7".into()),
                ("AB", "3".into()),
                ("B", "?".into()),
                ("", "5".into()),
            ]),
            shaded: vec![],
        };
        assert_eq!(
            serde_json::to_value(&v).unwrap(),
            json!({"type":"venn","sets":["A","B"],"regions":{"":"5","A":"7","AB":"3","B":"?"}})
        );
        let s = Figure::Venn {
            sets: vec!["A".into(), "B".into(), "C".into()],
            regions: Labels::new(),
            shaded: vec!["AB".into(), "ABC".into()],
        };
        assert_eq!(
            serde_json::to_value(&s).unwrap()["shaded"],
            json!(["AB", "ABC"])
        );
        let w = Figure::Rect {
            w: 8,
            h: 3,
            equal_sides: false,
            highlight: None,
            labels: labels([("w", "60 − 2x".into())]),
            wall: Some(Side::Top),
        };
        assert_eq!(serde_json::to_value(&w).unwrap()["wall"], "top");
        // Old rectangles read back without a wall and do not gain the field.
        let old: Figure = serde_json::from_value(json!({"type":"rect","w":8,"h":5,
            "equal_sides":false,"labels":{}}))
        .unwrap();
        assert!(serde_json::to_value(&old).unwrap().get("wall").is_none());
        for f in [v, s, w, old] {
            let back: Figure = serde_json::from_value(serde_json::to_value(&f).unwrap()).unwrap();
            assert_eq!(back, f);
        }
        let names: Vec<String> = ["A", "B", "C"].iter().map(|x| x.to_string()).collect();
        assert_eq!(
            venn_regions(&names),
            ["", "A", "B", "AB", "C", "AC", "BC", "ABC"]
        );
    }

    #[test]
    fn cycle_26_figures_serialize_as_documented() {
        let c = Figure::Clock {
            hour: 3,
            minute: 40,
        };
        assert_eq!(
            serde_json::to_value(&c).unwrap(),
            json!({"type":"clock","hour":3,"minute":40})
        );
        let k = Figure::Coins {
            items: vec![500, 200, 50, 20, 20, 5],
        };
        assert_eq!(
            serde_json::to_value(&k).unwrap(),
            json!({"type":"coins","items":[500,200,50,20,20,5]})
        );
        let pt = |x: f64, y: f64, l: &str| GraphPoint {
            x,
            y,
            label: Some(l.into()),
        };
        let g = Figure::Graph {
            x_range: [-5, 5],
            y_range: [-4, 4],
            x_step: 1,
            y_step: 1,
            poly: None,
            points: vec![],
            tangent_at: None,
            lines: vec![GraphLine {
                kind: LineKind::Vertical,
                at: 2,
                label: "x = 2".into(),
                slope: None,
            }],
            polygons: vec![GraphPolygon {
                points: vec![pt(1.0, 1.0, "A"), pt(4.0, 1.0, "B"), pt(1.0, 3.0, "C")],
            }],
            circles: vec![],
            vectors: vec![],
            curves: vec![],
            areas: vec![],
            borders: vec![],
        };
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            json!({"type":"graph","x_range":[-5,5],"y_range":[-4,4],"x_step":1,"y_step":1,
                   "points":[],"lines":[{"kind":"vertical","at":2,"label":"x = 2"}],
                   "polygons":[{"points":[{"x":1.0,"y":1.0,"label":"A"},
                     {"x":4.0,"y":1.0,"label":"B"},{"x":1.0,"y":3.0,"label":"C"}]}]})
        );
        // Old graphs (no lines/polygons) read back unchanged and do not gain the fields.
        let old: Figure = serde_json::from_value(json!({"type":"graph","x_range":[-1,1],
            "y_range":[-1,1],"x_step":1,"y_step":1,"points":[]}))
        .unwrap();
        let ov = serde_json::to_value(&old).unwrap();
        assert!(ov.get("lines").is_none() && ov.get("polygons").is_none());
        for f in [c, k, g, old] {
            let back: Figure = serde_json::from_value(serde_json::to_value(&f).unwrap()).unwrap();
            assert_eq!(back, f);
            assert_eq!(f.label("x"), None);
        }
    }

    #[test]
    fn world_13_graph_fields_serialize_as_documented() {
        let g = Figure::Graph {
            x_range: [-4, 8],
            y_range: [-9, 3],
            x_step: 1,
            y_step: 1,
            poly: None,
            points: vec![GraphPoint {
                x: 2.0,
                y: -3.0,
                label: Some("C".into()),
            }],
            tangent_at: None,
            lines: vec![],
            polygons: vec![],
            circles: vec![GraphCircle {
                cx: 2.0,
                cy: -3.0,
                r: 5.0,
            }],
            vectors: vec![
                GraphVector {
                    from: [0.0, 0.0],
                    to: [3.0, 4.0],
                    label: Some("u".into()),
                },
                GraphVector {
                    from: [1.0, 2.0],
                    to: [4.0, -1.0],
                    label: None,
                },
            ],
            curves: vec![],
            areas: vec![],
            borders: vec![],
        };
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            json!({"type":"graph","x_range":[-4,8],"y_range":[-9,3],"x_step":1,"y_step":1,
                   "points":[{"x":2.0,"y":-3.0,"label":"C"}],
                   "circles":[{"cx":2.0,"cy":-3.0,"r":5.0}],
                   "vectors":[{"from":[0.0,0.0],"to":[3.0,4.0],"label":"u"},
                              {"from":[1.0,2.0],"to":[4.0,-1.0]}]})
        );
        let back: Figure = serde_json::from_value(serde_json::to_value(&g).unwrap()).unwrap();
        assert_eq!(back, g);
        // Older graphs do not gain the fields.
        let old: Figure = serde_json::from_value(json!({"type":"graph","x_range":[-1,1],
            "y_range":[-1,1],"x_step":1,"y_step":1,"points":[]}))
        .unwrap();
        let ov = serde_json::to_value(&old).unwrap();
        assert!(ov.get("circles").is_none() && ov.get("vectors").is_none());
    }

    #[test]
    fn world_12_figures_serialize_as_documented() {
        let b = Figure::BarChart {
            categories: vec!["🍎".into(), "🍌".into()],
            values: vec![12, 7],
            axis_max: 14,
            axis_step: 2,
            glyph: None,
            glyph_value: None,
            category_names: vec![],
        };
        assert_eq!(
            serde_json::to_value(&b).unwrap(),
            json!({"type":"bar_chart","categories":["🍎","🍌"],"values":[12,7],
                   "axis_max":14,"axis_step":2})
        );
        let p = Figure::BarChart {
            categories: vec!["🐱".into()],
            values: vec![5],
            axis_max: 6,
            axis_step: 2,
            glyph: Some("⭐".into()),
            glyph_value: Some(2),
            category_names: vec![],
        };
        let pv = serde_json::to_value(&p).unwrap();
        assert_eq!(pv["glyph"], "⭐");
        assert_eq!(pv["glyph_value"], 2);
        let t = Figure::Table {
            categories: vec!["🚲".into()],
            values: vec![6],
            category_names: vec![],
        };
        assert_eq!(
            serde_json::to_value(&t).unwrap(),
            json!({"type":"table","categories":["🚲"],"values":[6]})
        );
        let pie = Figure::PieChart {
            sectors: vec![
                Sector {
                    label: "🚶".into(),
                    angle: 90,
                    text: None,
                    name: None,
                },
                Sector {
                    label: "🚌".into(),
                    angle: 270,
                    text: Some("75%".into()),
                    name: None,
                },
            ],
            spinner: false,
        };
        assert_eq!(
            serde_json::to_value(&pie).unwrap(),
            json!({"type":"pie_chart","sectors":[{"label":"🚶","angle":90},
                   {"label":"🚌","angle":270,"text":"75%"}],"spinner":false})
        );
        // Additive names: sent only when present.
        let named = Figure::Table {
            categories: vec!["🚲".into()],
            values: vec![6],
            category_names: vec![L10n::same("bike")],
        };
        assert_eq!(
            serde_json::to_value(&named).unwrap()["category_names"][0]["ca"],
            "bike"
        );
        let old: Figure =
            serde_json::from_value(json!({"type":"table","categories":["🚲"],"values":[6]}))
                .unwrap();
        assert_eq!(old, t);
        for f in [b, p, t, pie, named] {
            let back: Figure = serde_json::from_value(serde_json::to_value(&f).unwrap()).unwrap();
            assert_eq!(back, f);
            assert_eq!(f.label("x"), None);
        }
    }
}
