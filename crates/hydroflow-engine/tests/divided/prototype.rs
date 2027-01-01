//! Agreement with the Python prototype, whose results `fixture.py` stored.

use crate::tools::{FREE, closed, gap, mesh};

const LIMIT: f64 = 1e-11;

fn compare(name: &str, text: &str, periodic: bool, friction: f64) {
    let mut lines = text.lines();
    let levels = lines.next().unwrap().split(' ');
    let levels: Vec<u32> = levels.map(|l| l.parse().unwrap()).collect();
    let lists: Vec<Vec<f64>> = lines
        .map(|line| line.split(' ').map(|x| x.parse().unwrap()).collect())
        .collect();
    let [bed, h, speeds, last_h, last_speeds, steps] = &lists[..] else {
        panic!("six lists expected");
    };
    let mesh = mesh(6, 5, 1.0, &levels, periodic);
    let mut run = closed(mesh, bed.clone(), friction, h.clone(), Some(speeds.clone()));
    let taken: Vec<f64> = (steps.iter()).map(|_| run.step(FREE).unwrap().dt).collect();
    let (h, u) = (gap(run.h(), last_h), gap(run.speeds(), last_speeds));
    let dt = gap(&taken, steps);
    println!("{name}: depth {h:.1e}, speed {u:.1e}, step {dt:.1e}, limit {LIMIT:.0e}");
    assert!(h <= LIMIT && u <= LIMIT && dt <= LIMIT);
}

#[test]
fn a_closed_case_follows_the_prototype() {
    compare("closed", include_str!("closed.txt"), false, 0.0);
}

/// The prototype forgets the weight of walls in the friction: this case has none.
#[test]
fn a_periodic_case_with_friction_follows_the_prototype() {
    let text = include_str!("periodic_friction.txt");
    compare("periodic with friction", text, true, 0.03);
}
