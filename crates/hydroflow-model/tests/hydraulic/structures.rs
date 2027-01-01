use super::*;
use hydroflow_model::hydraulic::{Scheme, Structure};

/// Ten by eight cells of 2 m on a floor that rises by 0.1 m per column.
fn plain() -> HydraulicStudy {
    let mut study = study();
    (study.nx, study.ny) = (10, 8);
    (study.dx, study.dy) = (2.0, 2.0);
    study.bed = (0..80).map(|c| 0.1 * f64::from(c % 10)).collect();
    study.h = vec![1.0; 80];
    study.qx = vec![0.0; 80];
    study.qy = vec![0.0; 80];
    study.scheme = Some(Scheme::Staggered {});
    study
}

fn dyke() -> Value {
    json!({
        "id": "dyke",
        "line": [[10.0, 0.0], [10.0, 16.0]],
        "openings": [
            {"top_m": 0.9, "contraction": 0.5, "coefficient": 0.8},
            {"bottom_m": [1.0, 2.0], "coefficient": 0.95},
        ],
        "source": "Test",
    })
}

fn with(structures: Value) -> HydraulicStudy {
    HydraulicStudy {
        structures: serde_json::from_value(structures).unwrap(),
        ..plain()
    }
}

fn changed(path: &str, value: Value) -> Value {
    let mut dyke = dyke();
    *dyke.pointer_mut(path).unwrap() = value;
    dyke
}

#[test]
fn structures_round_trip_and_stay_absent_when_omitted() {
    assert!(
        !serde_json::to_string(&plain())
            .unwrap()
            .contains("structures")
    );
    let study = with(json!([dyke()]));
    study.validate().unwrap();
    let document = serde_json::to_value(&study).unwrap();
    assert_eq!(document["structures"], json!([dyke()]));
    assert_eq!(
        serde_json::from_value::<HydraulicStudy>(document).unwrap(),
        study
    );
}

#[test]
fn openings_follow_the_ground_the_line_and_the_contraction() {
    let faces = with(json!([dyke()])).face_openings().unwrap();
    assert_eq!(faces.len(), 16);
    for (k, face) in faces.iter().enumerate() {
        let j = k / 2;
        assert_eq!((face.axis, face.cell, face.sign), (0, [5, j], 1.0));
        assert_eq!((face.structure, face.opening), (0, Some(k % 2)));
        assert_eq!(face.direction, [1.0, 0.0]);
        if k % 2 == 0 {
            // From the higher bed, 0.5 m, half of the 0.4 m below the gate.
            assert_eq!((face.bottom, face.coefficient), (0.5, 0.8));
            assert!((face.top - 0.7).abs() < 1e-15);
        } else {
            let crest = 1.0 + (j as f64 + 0.5) / 8.0;
            assert!((face.bottom - crest).abs() < 1e-15 && face.top.is_infinite());
        }
    }
    // The ground closes a part of a low opening and raises the rest of it.
    let low = json!({"id": "low", "line": [[0.0, 8.0], [20.0, 8.0]], "direction": [3.0, 4.0],
        "openings": [{"bottom_m": 0.25, "top_m": 0.55, "contraction": 1.0, "coefficient": 1.0}],
        "source": "Test"});
    let faces = with(json!([low])).face_openings().unwrap();
    for (i, face) in faces.iter().enumerate() {
        let bed = 0.1 * i as f64;
        assert_eq!((face.axis, face.cell, face.sign), (1, [i, 4], -1.0));
        assert_eq!(face.direction, [0.6, 0.8]);
        assert_eq!(face.bottom, bed.max(0.25));
        assert!((face.top - bed.max(0.55)).abs() < 1e-15);
    }
    let wall = json!({"id": "wall", "line": [[4.0, 4.0], [8.0, 4.0]], "openings": [],
        "source": "Test"});
    for face in with(json!([wall])).face_openings().unwrap() {
        assert_eq!((face.opening, face.top), (None, face.bottom));
    }
}

#[test]
fn incomplete_or_impossible_structures_are_refused() {
    for (path, value, part) in [
        ("/source", json!("  "), "source"),
        ("/line", json!([[10.0, 0.0]]), "at least two points"),
        ("/line/1", json!([10.0, 18.0]), "line[1] lies outside"),
        ("/line/1", json!([10.1, 0.3]), "separates no two"),
        (
            "/line",
            json!([[0.0, 0.0], [0.0, 16.0]]),
            "separates no two",
        ),
        (
            "/openings/0",
            json!({"top_m": 0.9, "coefficient": 0.8}),
            "contraction is required",
        ),
        (
            "/openings/1",
            json!({"contraction": 0.6, "coefficient": 0.8}),
            "only with top_m",
        ),
        ("/openings/0/contraction", json!(0.0), "contraction"),
        ("/openings/0/contraction", json!(1.1), "contraction"),
        ("/openings/0/coefficient", json!(0.0), "coefficient"),
        ("/openings/1/coefficient", json!(1.6), "coefficient"),
        (
            "/openings/1/bottom_m",
            json!([1.0, 2.0, 3.0]),
            "one per point",
        ),
        ("/openings/1/bottom_m", json!(0.8), "overlap in height"),
        ("/openings/0/top_m", json!(0.4), "below the ground"),
        (
            "/openings/0",
            json!({"bottom_m": 1.0, "top_m": [1.5, 1.0], "contraction": 1.0, "coefficient": 1.0}),
            "above bottom_m",
        ),
    ] {
        reject(&with(json!([changed(path, value)])), part);
    }
    let mut sloped = dyke();
    sloped["direction"] = json!([0.0, 0.0]);
    reject(&with(json!([sloped])), "direction");
    sloped["direction"] = json!([0.0, -2.0]);
    reject(&with(json!([sloped])), "parallel");
    let mut study = with(json!([dyke()]));
    study.structures[0].line[0][0] = f64::NAN;
    reject(&study, "line must be finite");
}

/// Four by four cells of 1 m.
fn square(bed: f64, structure: Value) -> HydraulicStudy {
    HydraulicStudy {
        nx: 4,
        ny: 4,
        dx: 1.0,
        dy: 1.0,
        bed: vec![bed; 16],
        h: vec![1.0; 16],
        qx: vec![0.0; 16],
        qy: vec![0.0; 16],
        ..with(json!([structure]))
    }
}

#[test]
fn ground_never_lifts_the_useful_ceiling() {
    let gate = |bottom: f64| {
        json!({"id": "gate", "line": [[2.0, 0.0], [2.0, 4.0]], "source": "Test", "openings": [
            {"bottom_m": bottom, "top_m": 1.0, "contraction": 0.5, "coefficient": 1.0}]})
    };
    // The jet reaches 0.5 m above a sill at zero.
    reject(&square(0.6, gate(0.0)), "below the ground");
    reject(&square(0.5, gate(0.0)), "below the ground");
    for face in square(0.4, gate(0.0)).face_openings().unwrap() {
        assert_eq!((face.bottom, face.top), (0.4, 0.5));
    }
    // A higher sill keeps the jet above the same ground.
    for face in square(0.6, gate(0.8)).face_openings().unwrap() {
        assert!((face.top - 0.9).abs() < 1e-15 && face.bottom == 0.8);
    }
}

/// Four by six cells of 1 m, with openings along a line from south to north.
fn contact(bed: f64, openings: Value) -> HydraulicStudy {
    let line = json!([[2.0, 0.0], [2.0, 6.0]]);
    tall(
        bed,
        json!([{"id": "gate", "line": line, "source": "Test", "openings": openings}]),
    )
}

/// Four by six cells of 1 m.
fn tall(bed: f64, structures: Value) -> HydraulicStudy {
    let mut study = square(
        bed,
        json!({"id": "x", "line": [], "openings": [], "source": ""}),
    );
    study.structures = serde_json::from_value(structures).unwrap();
    study.ny = 6;
    study.bed = vec![bed; 24];
    study.h = vec![1.0; 24];
    (study.qx, study.qy) = (vec![0.0; 24], vec![0.0; 24]);
    study
}

#[test]
fn levels_in_contact_stay_in_contact() {
    let gate =
        |top: Value| json!({"bottom_m": 0.0, "top_m": top, "contraction": 1.0, "coefficient": 1.0});
    // The ground reaches the ceiling everywhere. Rounding must not leave a slit.
    let closed = contact(0.3, json!([gate(json!([0.3, 0.3]))]));
    reject(&closed, "below the ground");
    for top in [json!(0.3), json!([0.3, 0.3])] {
        for face in contact(0.0, json!([gate(top)])).face_openings().unwrap() {
            assert_eq!(face.top, 0.3);
        }
    }
    // In contact along the line, in each of the forms, either one listed first.
    let levels = [
        json!(0.3),
        json!([0.3, 0.3]),
        json!([0.3, 0.7]),
        json!([0.7, 0.1]),
    ];
    for top in &levels {
        for bottom in &levels {
            let value = |v: &Value, k: usize| v.get(k).unwrap_or(v).as_f64().unwrap();
            if (0..2).any(|k| value(bottom, k) < value(top, k)) {
                continue;
            }
            let upper = json!({"bottom_m": bottom, "coefficient": 1.0});
            for turn in [false, true] {
                let mut openings = [gate(top.clone()), upper.clone()];
                if turn {
                    openings.reverse();
                }
                let faces = contact(0.0, json!(openings)).face_openings().unwrap();
                for pair in faces.chunks(2) {
                    let [low, high] = if turn {
                        [pair[1], pair[0]]
                    } else {
                        [pair[0], pair[1]]
                    };
                    assert!(low.top <= high.bottom && low.top > low.bottom);
                }
            }
        }
    }
}

/// The ground follows the ceiling of a gate and touches it in the middle of each cell side.
#[test]
fn a_sloping_ceiling_on_the_ground_is_closed() {
    let gate = |points: &[f64], turn: bool, lift: f64| {
        let mut points = points.to_vec();
        if turn {
            points.reverse();
        }
        let line: Vec<_> = points.iter().map(|y| [2.0, *y]).collect();
        let top: Vec<_> = points.iter().map(|y| 0.125 + 0.125 * y + lift).collect();
        let mut study = tall(
            0.0,
            json!([{"id": "gate", "line": line, "source": "Test", "openings": [
            {"bottom_m": 0.0, "top_m": top, "contraction": 1.0, "coefficient": 1.0}]}]),
        );
        study.bed = (0..24).map(|c| (f64::from(c / 4) + 1.5) / 8.0).collect();
        study
    };
    let middles = [
        0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0,
    ];
    let thirds = [0.0, 1.1, 2.3, 2.9, 4.7, 6.0];
    // A point beside a row of centres, nearer than the rounding of the coordinates.
    let beside = [0.0, 1.500_000_4, 6.0];
    for points in [
        &[0.0, 6.0][..],
        &[0.0, 3.0, 6.0],
        &middles,
        &thirds,
        &beside,
    ] {
        for turn in [false, true] {
            reject(&gate(points, turn, 0.0), "below the ground");
            reject(&gate(points, turn, 9e-5), "below the ground");
            let open = gate(points, turn, 2e-4).face_openings().unwrap();
            assert!(open.iter().all(|face| face.top > face.bottom));
        }
    }
    // The same beside a centre on a grid whose size is not a round number.
    let size = 0.666_666_6;
    let mut study = tall(
        0.0,
        json!([{"id": "gate", "line": [[1.25, 0.0], [1.25, 1.0], [1.25, 4.0 - 4e-7]],
            "source": "Test", "openings": [{"bottom_m": 0.0,
            "top_m": [0.125, 0.25, (5.0 - 4e-7) / 8.0], "contraction": 1.0, "coefficient": 1.0}]}]),
    );
    (study.dx, study.dy) = (size, size);
    study.bed = (0..24)
        .map(|c| (1.0 + (f64::from(c / 4) + 0.5) * size) / 8.0)
        .collect();
    reject(&study, "below the ground");
}

/// The line meets a row of centres at a very small angle. A coarse rounding moved the crossing
/// past the middle point, which opened 5 cm above the ground.
#[test]
fn a_line_that_grazes_a_row_of_centres_keeps_its_levels() {
    let gate = json!({"id": "gate", "line": [[0.0, 14.999983], [20.0, 15.000003], [40.0, 15.000023]],
        "direction": [1.0, 1.0], "source": "Test", "openings": [
            {"bottom_m": 0.0, "top_m": [0.1, 0.6, 1.1], "contraction": 1.0, "coefficient": 1.0}]});
    let mut study = square(0.55, gate);
    (study.dx, study.dy) = (10.0, 10.0);
    let faces = study.face_openings().unwrap();
    let crossing = faces.iter().find(|face| face.axis == 0).unwrap();
    assert!((crossing.top - 0.55).abs() < 1e-9 && crossing.cell == [2, 1]);
    study.bed[8..].fill(1.1);
    reject(&study, "below the ground");
    // Along the row within rounding: the true crossing is beside another link.
    let gate = json!({"id": "gate", "line": [[10.0, 14.999_999_999_996_362], [40.0, 15.000_000_000_007_276]],
        "direction": [1.0, 1.0], "source": "Test", "openings": [
            {"bottom_m": 0.0, "top_m": [0.1, 1.6], "contraction": 1.0, "coefficient": 1.0}]});
    let mut study = square(2.0, gate);
    (study.dx, study.dy) = (10.0, 10.0);
    study.bed[4..6].fill(0.45);
    reject(&study, "below the ground");
}

#[test]
fn structures_that_touch_between_two_centres_are_refused() {
    let wall =
        |id: &str, line: Value| json!({"id": id, "line": line, "openings": [], "source": "Test"});
    let low = wall("low", json!([[0.0, 0.75], [2.0, 2.75], [4.0, 0.75]]));
    let high = |tip: f64| wall("high", json!([[0.0, 4.75], [2.0, tip], [4.0, 4.75]]));
    reject(
        &tall(0.0, json!([low, high(2.75)])),
        "segments 0 and 1, the line comes within 1 mm of segment 0 of structures[1] \"high\"",
    );
    reject(&tall(0.0, json!([low, high(2.7505)])), "within 1 mm");
    tall(0.0, json!([low, high(2.8)])).validate().unwrap();
    // A right angle, but for rounding, whose tip on a side holds no centre.
    let tip = wall(
        "tip",
        json!([[1.000_004, 1.0], [2.0, 0.0], [2.999_996, 1.0]]),
    );
    reject(&tall(0.0, json!([tip])), "a side of the domain");
    let eight = json!([
        [0.0, 0.75],
        [2.0, 2.75],
        [4.0, 0.75],
        [4.0, 4.75],
        [2.0, 2.75],
        [0.0, 4.75],
        [0.0, 0.75]
    ]);
    reject(
        &tall(0.0, json!([wall("eight", eight)])),
        "within 1 mm of segment",
    );
}

#[test]
fn a_direction_only_has_to_cross_the_segments_with_a_face() {
    let bent = |line: Value| {
        square(
            0.0,
            json!({"id": "bent", "line": line, "direction": [1.0, 0.0],
            "openings": [{"coefficient": 1.0}], "source": "Test"}),
        )
    };
    // The first segment follows a side of the domain.
    let study = bent(json!([[0.0, 0.0], [2.0, 0.0], [2.0, 4.0]]));
    assert_eq!(study.face_openings().unwrap().len(), 4);
    reject(
        &bent(json!([[0.0, 1.0], [2.0, 1.0], [2.0, 4.0]])),
        "parallel to segment 0",
    );
}

#[test]
fn every_opening_must_cross_a_cell_side() {
    let wind = |direction: [f64; 2]| {
        json!({"id": "slit", "line": [[1.7, 0.0], [2.3, 4.0]], "direction": direction,
            "openings": [{"coefficient": 1.0}], "source": "Test"})
    };
    reject(&square(0.0, wind([0.0, 1.0])), "openings[0] lets nothing");
    square(0.0, wind([0.1, 1.0])).validate().unwrap();
    // Open only on the sides that the jet runs along.
    let corner = json!({"id": "corner", "line": [[2.0, 0.0], [2.1, 2.0], [4.0, 2.1]],
        "direction": [1.0, 0.0], "source": "Test",
        "openings": [{"top_m": 0.5, "contraction": 1.0, "coefficient": 1.0}]});
    let mut study = square(0.0, corner);
    study.validate().unwrap();
    for j in 0..2 {
        study.bed[4 * j + 1] = 1.0;
    }
    reject(&study, "openings[0] lets nothing");
}

#[test]
fn openings_do_not_overlap_anywhere_along_the_line() {
    let pair = |low: Value, high: Value| {
        json!({"id": "deck", "line": [[2.0, 1.0], [2.0, 2.0]], "source": "Test", "openings": [
            {"top_m": low, "contraction": 1.0, "coefficient": 1.0},
            {"bottom_m": high, "coefficient": 1.0}]})
    };
    // Apart at the middle of the only side, not at the start.
    for high in [json!([0.8, 1.4]), json!([1.4, 0.8])] {
        reject(&square(0.0, pair(json!(1.0), high)), "overlap in height");
    }
    let touching = square(0.0, pair(json!([0.9, 1.4]), json!([0.9, 1.4])));
    touching.validate().unwrap();
    // One above the other at each end, in turn.
    let mut crossing = pair(json!(1.0), json!(1.0));
    crossing["openings"] = json!([
        {"bottom_m": [1.0, 3.0], "top_m": [2.0, 4.0], "contraction": 1.0, "coefficient": 1.0},
        {"bottom_m": [3.0, 1.0], "top_m": [4.0, 2.0], "contraction": 1.0, "coefficient": 1.0},
    ]);
    reject(&square(0.0, crossing), "overlap in height along segment 0");
}

#[test]
fn a_reversed_structure_is_the_same() {
    let line = [[1.0, 0.0], [5.2, 6.9], [13.0, 8.1], [20.0, 13.0]];
    let bottom = [0.31, 0.77, 0.93, 1.21];
    let structure = |turn: bool| {
        let (mut line, mut bottom) = (line, bottom);
        if turn {
            line.reverse();
            bottom.reverse();
        }
        json!({"id": "dyke", "line": line, "source": "Test", "openings": [
            {"bottom_m": bottom, "top_m": 1.7, "contraction": 0.7, "coefficient": 0.9}]})
    };
    let faces = with(json!([structure(false)])).face_openings().unwrap();
    let mut back = with(json!([structure(true)])).face_openings().unwrap();
    for face in &mut back {
        face.direction = face.direction.map(|x| -x);
        face.sign = -face.sign;
    }
    assert_eq!(faces, back);
}

#[test]
fn missing_or_unknown_fields_are_not_read() {
    for name in ["id", "line", "openings", "source"] {
        let mut dyke = dyke();
        dyke.as_object_mut().unwrap().remove(name);
        let error = serde_json::from_value::<Structure>(dyke).unwrap_err();
        assert!(error.to_string().contains(name), "{error}");
    }
    for (path, value, part) in [
        ("/id", json!(""), ""),
        ("/openings/1", json!({"bottom_m": 1.0}), "coefficient"),
        ("/openings/1/bottom_m", Value::Null, "elevation in metres"),
        ("/openings/1/bottom_m", json!("1"), "elevation in metres"),
        (
            "/openings/1",
            json!({"coefficient": 1.0, "width": 2.0}),
            "width",
        ),
    ] {
        let error = serde_json::from_value::<Structure>(changed(path, value)).unwrap_err();
        assert!(error.to_string().contains(part), "{error}");
    }
}

#[test]
fn structures_do_not_share_names_sides_or_gains() {
    let moved = |id: &str, x: f64, coefficient: f64| {
        json!({"id": id, "line": [[x, 0.0], [x, 16.0]], "source": "Test",
            "openings": [{"coefficient": coefficient}]})
    };
    reject(&with(json!([dyke(), moved("dyke", 4.0, 1.0)])), "unique");
    reject(
        &with(json!([dyke(), moved("weir", 10.4, 1.0)])),
        "shares a cell side with structures[0] \"dyke\"",
    );
    let pair = |x, c| with(json!([moved("a", 8.0, 1.2), moved("b", x, c)]));
    reject(&pair(10.0, 1.2), "coefficient above 1");
    pair(10.0, 1.0).validate().unwrap();
    pair(12.0, 1.2).validate().unwrap();
}

#[test]
fn only_the_staggered_scheme_takes_structures() {
    for scheme in [
        None,
        Some(json!({"kind": "first_order"})),
        Some(json!({"kind": "second_order"})),
    ] {
        let mut study = with(json!([dyke()]));
        study.scheme = scheme.map(|scheme| serde_json::from_value(scheme).unwrap());
        reject(&study, "structures need the staggered scheme");
    }
}
