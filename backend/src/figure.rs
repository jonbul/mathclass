//! Figures: small JSON descriptions of a drawing sent with geometry questions and lessons
//! (`docs/API.md`, "Figures"). Sizes are drawing proportions; the text written on the drawing is
//! in `labels` (already formatted, language-neutral).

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
            Figure::Angles { .. } => return None,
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
        };
        let tv = serde_json::to_value(&t).unwrap();
        assert_eq!(tv["type"], "triangle");
        assert_eq!(tv["points"], json!([[0.0, 0.0], [8.0, 0.0], [3.0, 4.0]]));
        assert_eq!(tv["right_angle"], json!(null));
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
        let c: Figure = serde_json::from_value(json!({"type":"cuboid","l":6,"w":4,"h":3,
            "labels":{"l":"6 cm"}}))
        .unwrap();
        assert_eq!(c.label("l"), Some("6 cm"));
        assert_eq!(c.label("w"), None);
    }
}
