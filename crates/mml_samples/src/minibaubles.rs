//! Small layered Christmas baubles, 35 % of the 10 cm layered bauble
//! (about 34 mm across): four sheets of 3 mm plywood each, a thin frame
//! and a scene simple enough to stay strong at that size.

use crate::Builder;
use crate::layered::{Stack, cut_stack, fir, sheet_names, stack_framed, star};
use crate::shapes::*;
use crate::tests_projects::text_language;
use mml_core::Document;
use mml_core::geometry::{Path, bounds_of};
use mml_core::region::offset_paths;

/// Radius of a mini bauble: 35 % of the layered bauble's 48 mm.
pub(crate) const MINI: f64 = 48.0 * 0.35;
/// Frame along the edge of every sheet, mm.
const MINI_FRAME: f64 = 3.5;

/// Disc with its hanging loop, the loop's hole, and where the ground
/// starts below.
fn mini_outline() -> (Vec<Path>, Path) {
    let loop_at = point(0.0, MINI + 1.6);
    let outline = union(vec![
        vec![circle(point(0.0, 0.0), MINI)],
        vec![circle(loop_at, 3.4)],
    ]);
    (outline, circle(loop_at, 1.4))
}

/// The night sky with stars cut out of it, as (x, y, size).
fn sky(stars: &[(f64, f64, f64)]) -> Vec<Path> {
    let mut shapes = vec![vec![rect(-MINI, -MINI - 2.0, 2.0 * MINI, 2.0 * MINI + 2.0)]];
    for (x, y, size) in stars {
        shapes.push(vec![star(point(*x, *y), *size, size * 0.45)]);
    }
    difference(shapes)
}

/// Rolling snowy ground up to `heights` (left, middle, right).
fn hill(heights: (f64, f64, f64)) -> Path {
    let (left, middle, right) = heights;
    let bottom = -MINI - 2.0;
    polygon(&[
        (-MINI, bottom),
        (-MINI, left),
        (-MINI * 0.45, (left + middle) / 2.0 + 1.0),
        (0.0, middle),
        (MINI * 0.5, (middle + right) / 2.0 + 1.0),
        (MINI, right),
        (MINI, bottom),
    ])
}

/// Sheets of a mini bauble: back, sky, the scene, front frame; the
/// loop's hole goes through all of them.
fn mini_stack(scene: Vec<Vec<Path>>, names: Vec<String>) -> Stack {
    let (outline, hole) = mini_outline();
    let mut stack = stack_framed(outline, scene, names, MINI_FRAME, false);
    for sheet in &mut stack.sheets {
        sheet.holes.push(hole.clone());
    }
    stack
}

fn build(language: &str, id: &'static str, scene: impl FnOnce() -> Vec<Vec<Path>>) -> Document {
    let b = Builder::new(text_language(language), id);
    let scene = scene();
    let names = sheet_names(&b, scene.len() + 2);
    cut_stack(b, mini_stack(scene, names))
}

/// A tall fir on a snowy hill under three stars.
pub fn mini_bauble_fir(language: &str) -> Document {
    build(language, "mini_bauble_fir", || {
        vec![
            sky(&[(-7.0, 6.5, 3.0), (6.5, 8.5, 2.7), (8.0, 0.5, 2.6)]),
            union(vec![
                vec![hill((-8.0, -10.0, -7.0))],
                vec![fir(point(0.0, -10.5), 20.0)],
            ]),
        ]
    })
}

/// A snowman with a hat on the hill, a star and a moon in the sky.
pub fn mini_bauble_snowman(language: &str) -> Document {
    build(language, "mini_bauble_snowman", || {
        let moon = difference(vec![
            vec![circle(point(-6.5, 7.0), 3.2)],
            vec![circle(point(-5.0, 8.0), 2.7)],
        ]);
        let mut sky = sky(&[(6.5, 8.0, 2.8), (1.5, 11.5, 2.6)]);
        sky = difference(vec![sky, moon]);
        let snowman = union(vec![
            vec![circle(point(1.0, -8.5), 5.2)],
            vec![circle(point(1.0, -1.0), 3.8)],
            vec![circle(point(1.0, 4.6), 2.7)],
            // Hat: brim and crown.
            vec![rect(-2.2, 6.6, 6.4, 1.1)],
            vec![rect(-0.9, 7.4, 3.8, 3.0)],
        ]);
        vec![sky, union(vec![vec![hill((-9.0, -11.0, -9.5))], snowman])]
    })
}

/// A snowy cottage with a lit window, a fir beside it, a full moon.
pub fn mini_bauble_cottage(language: &str) -> Document {
    build(language, "mini_bauble_cottage", || {
        let sky = difference(vec![
            sky(&[(-8.0, 4.0, 2.6), (9.0, 1.5, 2.6)]),
            vec![circle(point(5.5, 8.5), 2.6)],
        ]);
        let house = difference(vec![
            union(vec![
                vec![rect(-7.5, -10.0, 10.0, 8.0)],
                // Roof overhanging the walls, and the chimney.
                vec![polygon(&[(-9.0, -2.5), (-2.5, 4.0), (4.0, -2.5)])],
                vec![rect(0.0, -1.0, 1.8, 4.0)],
            ]),
            // A window and the door (smaller openings would only
            // scorch at this size).
            vec![rect(-6.0, -6.2, 2.6, 2.6)],
            vec![rect(-1.0, -10.5, 2.4, 4.6)],
        ]);
        vec![
            sky,
            union(vec![
                vec![hill((-10.0, -11.0, -10.5))],
                house,
                vec![fir(point(8.0, -11.0), 13.0)],
            ]),
        ]
    })
}

/// A deer leaping over the hill under the stars.
pub fn mini_bauble_deer(language: &str) -> Document {
    build(language, "mini_bauble_deer", || {
        // Legs and antlers thickened, or they would burn away at this size.
        let deer = crate::art::silhouette(crate::art::LEAPING_DEER, 15.0, false);
        let deer = offset_paths(&deer, 0.35);
        let bounds = bounds_of(&deer);
        let deer = crate::art::placed(&deer, -bounds.width() / 2.0 - 1.0, -8.5);
        vec![
            sky(&[(-8.0, 8.5, 2.7), (6.5, 9.5, 2.9), (0.5, 12.0, 2.6)]),
            union(vec![vec![hill((-8.0, -10.5, -9.0))], deer]),
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mini_baubles_are_a_third_of_the_big_one_and_hold_together() {
        for build in [
            mini_bauble_fir,
            mini_bauble_snowman,
            mini_bauble_cottage,
            mini_bauble_deer,
        ] {
            let document = build("fr");
            let paths: Vec<Path> = document
                .shapes
                .iter()
                .filter(|shape| {
                    document
                        .layer(shape.layer)
                        .is_some_and(|layer| layer.output)
                })
                .flat_map(|shape| shape.world_paths())
                .collect();
            assert!(!paths.is_empty());
            // Every sheet outline is the disc and its loop, about 34 mm
            // by 39 mm (the boards may turn them).
            let long = MINI + 1.6 + 3.4 + MINI;
            let sheets = paths
                .iter()
                .filter(|path| {
                    let bounds = path.bounds();
                    let (small, large) = if bounds.width() < bounds.height() {
                        (bounds.width(), bounds.height())
                    } else {
                        (bounds.height(), bounds.width())
                    };
                    (small - 2.0 * MINI).abs() < 0.5 && (large - long).abs() < 0.5
                })
                .count();
            assert_eq!(sheets, 4, "four sheets");
        }
    }
}
