use hydroflow_engine::solver2d::{Restart, integrate_threaded_with_workers};
use hydroflow_model::hydraulic::{
    Boundaries, Boundary, Enrichment, HydraulicStudy, Interpolation, Manning, Roughness, Sample,
    Scheme, Signal, Stop,
};

pub const G: f64 = 9.81;

pub fn first() -> Option<Scheme> {
    None
}

pub fn second() -> Option<Scheme> {
    Some(Scheme::SecondOrder { enrichment: None })
}

pub fn enriched() -> Option<Scheme> {
    let enrichment = Some(Enrichment { threshold: 0.0 });
    Some(Scheme::SecondOrder { enrichment })
}

pub fn rough(n: f64) -> Option<Manning> {
    Some(Manning {
        default: Roughness {
            n,
            source: "Test".into(),
        },
        zones: vec![],
        zone_ids: vec![],
    })
}

/// A dry grid whose bed follows from the cell indices.
pub fn dry(
    (nx, ny): (usize, usize),
    [dx, dy]: [f64; 2],
    bed: impl Fn(usize, usize) -> f64,
    seconds: f64,
) -> HydraulicStudy {
    let zero = vec![0.0; nx * ny];
    HydraulicStudy {
        schema_version: 1,
        nx,
        ny,
        dx,
        dy,
        gravity: G,
        cfl: 0.9,
        dry_depth: 1e-6,
        bed: (0..nx * ny).map(|c| bed(c % nx, c / nx)).collect(),
        h: zero.clone(),
        qx: zero.clone(),
        qy: zero,
        manning: None,
        scheme: None,
        boundaries: Some(Boundaries::default()),
        structures: vec![],
        division: None,
        stop: Stop::Time(seconds),
    }
}

pub fn river(discharge_m3_s: Signal) -> Boundary {
    Boundary::RiverInflow {
        discharge_m3_s,
        slope: None,
    }
}

pub fn level(stage: f64) -> Boundary {
    Boundary::RiverLevel {
        stage_m: Signal::Constant(stage),
    }
}

pub fn normal(slope: f64) -> Boundary {
    Boundary::NormalDepth { slope }
}

pub fn series(points: &[(f64, f64)]) -> Signal {
    Signal::Series {
        interpolation: Interpolation::Linear,
        samples: points
            .iter()
            .map(|&(time_s, value)| Sample { time_s, value })
            .collect(),
    }
}

/// Conditions from the south or west, each up to its last face.
pub fn split(parts: &[(usize, Boundary)]) -> Boundary {
    let mut faces = vec![];
    for (part, (end, _)) in (0..).zip(parts) {
        faces.resize(*end, part);
    }
    Boundary::Segments {
        parts: parts.iter().map(|(_, part)| part.clone()).collect(),
        faces,
    }
}

pub fn sides(study: &mut HydraulicStudy, west: Boundary, east: Boundary) {
    study.boundaries = Some(Boundaries {
        west,
        east,
        ..Default::default()
    });
}

/// Every accepted state. The step count bounds a run that stalls.
pub fn run(study: &HydraulicStudy, from: Option<&Restart>, threads: usize) -> Vec<Restart> {
    let mut states = vec![];
    integrate_threaded_with_workers(
        study,
        from,
        None,
        threads,
        |step, time, [h, qx, qy], balance, enriched, _| {
            states.push(Restart {
                step,
                time,
                h: h.to_vec(),
                qx: qx.to_vec(),
                qy: qy.to_vec(),
                balance,
                enriched: enriched.save(),
                faces: None,
                openings: None,
                fine: None,
            });
            Ok(true)
        },
    )
    .unwrap();
    states
}

/// Whether the study runs to its end.
pub fn try_run(study: &HydraulicStudy) -> Result<(), String> {
    integrate_threaded_with_workers(study, None, None, 1, |_, _, _, _, _, _| Ok(true)).map(|_| ())
}

/// The last accepted state only.
pub fn end(study: &HydraulicStudy) -> Restart {
    let mut last = None;
    integrate_threaded_with_workers(
        study,
        None,
        None,
        1,
        |step, time, [h, qx, qy], balance, _, _| {
            if matches!(study.stop, Stop::Time(t) if t == time)
                || matches!(study.stop, Stop::Steps(n) if n == step)
            {
                last = Some(Restart {
                    step,
                    time,
                    h: h.to_vec(),
                    qx: qx.to_vec(),
                    qy: qy.to_vec(),
                    balance,
                    enriched: None,
                    faces: None,
                    openings: None,
                    fine: None,
                });
            }
            Ok(true)
        },
    )
    .unwrap();
    last.unwrap()
}

pub fn volume(study: &HydraulicStudy, state: &Restart) -> f64 {
    state.h.iter().sum::<f64>() * study.dx * study.dy
}

/// The same problem flowing east, west, north or south.
pub fn turn(study: &HydraulicStudy, way: usize) -> HydraulicStudy {
    let mut s = study.clone();
    if way % 2 == 1 {
        for field in [&mut s.bed, &mut s.h, &mut s.qx, &mut s.qy] {
            field.chunks_mut(study.nx).for_each(<[f64]>::reverse);
        }
        s.qx.iter_mut().for_each(|q| *q = -*q);
        let b = s.boundaries.as_mut().unwrap();
        std::mem::swap(&mut b.west, &mut b.east);
        for side in [&mut b.south, &mut b.north] {
            if let Boundary::Segments { faces, .. } = side {
                faces.reverse();
            }
        }
    }
    if way >= 2 {
        let (nx, ny) = (s.nx, s.ny);
        let turned = |f: &[f64]| (0..nx * ny).map(|c| f[(c / ny) + (c % ny) * nx]).collect();
        let (qx, qy) = (turned(&s.qy), turned(&s.qx));
        (s.bed, s.h, s.qx, s.qy) = (turned(&s.bed), turned(&s.h), qx, qy);
        (s.nx, s.ny, s.dx, s.dy) = (ny, nx, s.dy, s.dx);
        let b = s.boundaries.take().unwrap();
        s.boundaries = Some(Boundaries {
            west: b.south,
            east: b.north,
            south: b.west,
            north: b.east,
        });
    }
    s
}

/// Depth and downstream discharge as if the flow ran east.
pub fn unturn(study: &HydraulicStudy, state: &Restart, way: usize) -> [Vec<f64>; 2] {
    let (nx, ny) = (study.nx, study.ny);
    let at = |i: usize, j: usize| {
        let i = if way % 2 == 1 { nx - 1 - i } else { i };
        if way >= 2 { j + i * ny } else { j * nx + i }
    };
    let along = if way >= 2 { &state.qy } else { &state.qx };
    let sign = if way % 2 == 1 { -1.0 } else { 1.0 };
    let cells = || (0..nx * ny).map(|c| at(c % nx, c / nx));
    [
        cells().map(|c| state.h[c]).collect(),
        cells().map(|c| sign * along[c]).collect(),
    ]
}
