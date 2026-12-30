//! Q12-N fixed mixed response. rustc --edition 2024 -O -C codegen-units=1 main.rs
//! BINARY CASE CURRENT SHEAR OUTPUT [AUDIT_DIRECTORY]; conditions must be exactly 0 0.
mod factor;
mod model;
#[cfg(test)]
mod tests;
use factor::Factor;
use model::{Layout, State};
use std::fs::{File, create_dir};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
const H: f64 = 1.0 / 16.0;
const DT: f64 = 1.0 / 32.0;
const HALF: f64 = DT / 2.0;

fn write_values(out: &mut impl Write, values: impl IntoIterator<Item = f64>) -> io::Result<usize> {
    let mut bytes = 0;
    for value in values {
        if !value.is_finite() {
            return Err(io::Error::other("nonfinite output"));
        }
        out.write_all(&value.to_le_bytes())?;
        bytes += 8;
    }
    Ok(bytes)
}
fn new_file(path: &Path) -> io::Result<BufWriter<File>> {
    Ok(BufWriter::new(File::create_new(path)?))
}
struct Audit {
    time: BufWriter<File>,
    eta: BufWriter<File>,
    psi: BufWriter<File>,
    pressure: BufWriter<File>,
    bytes: usize,
}
impl Audit {
    fn new(path: &Path, layout: &Layout) -> io::Result<Self> {
        create_dir(path)?;
        let mut mask = new_file(&path.join("mask.bin"))?;
        mask.write_all(&layout.mask.iter().map(|&x| x as u8).collect::<Vec<_>>())?;
        mask.flush()?;
        Ok(Self {
            time: new_file(&path.join("time.bin"))?,
            eta: new_file(&path.join("eta.bin"))?,
            psi: new_file(&path.join("psi.bin"))?,
            pressure: new_file(&path.join("pressure.bin"))?,
            bytes: layout.mask.len(),
        })
    }
    fn endpoint(&mut self, step: usize, state: &State, layout: &Layout) -> io::Result<()> {
        self.bytes += write_values(&mut self.time, [step as f64 * DT])?;
        self.bytes += write_values(&mut self.eta, state.eta.iter().copied())?;
        for face in 0..=layout.mask.len() {
            self.bytes += write_values(
                &mut self.psi,
                (0..2).map(|b| layout.coefficient(&state.psi, face, b)),
            )?;
        }
        Ok(())
    }
    fn close(mut self) -> io::Result<usize> {
        self.time.flush()?;
        self.eta.flush()?;
        self.psi.flush()?;
        self.pressure.flush()?;
        Ok(self.bytes)
    }
}
fn layout(case: &str) -> Option<(Layout, usize)> {
    let small = case.starts_with("small-") || case == "constant";
    let n = if small { 12 } else { 8192 };
    let mask = (0..n)
        .map(|i| match case {
            "one" | "small-one" => Some(1),
            "cubic" | "small-cubic" => Some(2),
            "mixed" => Some(if 2720 < i && i < 4256 { 1 } else { 2 }),
            "small-a" | "constant" => Some(if 2 < i && i < 8 { 1 } else { 2 }),
            "small-b" => Some(if 3 < i && i < 9 { 1 } else { 2 }),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some((Layout::new(mask), if small { 8 } else { 7168 }))
}
fn save(
    state: &mut State,
    layout: &Layout,
    endpoint: &mut Factor,
    step: usize,
    out: &mut impl Write,
) -> io::Result<usize> {
    layout.forcing(&state.eta, &mut state.acceleration);
    endpoint.solve(&mut state.acceleration);
    let mut bytes = write_values(out, [step as f64 * DT])?;
    bytes += write_values(out, state.eta.iter().copied())?;
    bytes += write_values(
        out,
        (0..state.eta.len()).map(|i| {
            (layout.coefficient(&state.psi, i, 0) + layout.coefficient(&state.psi, i + 1, 0)) / 2.0
        }),
    )?;
    bytes += write_values(
        out,
        (0..state.eta.len()).map(|i| {
            state.eta[i] - 0.5 * layout.divergence(&state.acceleration, i, 0)
                + 0.125 * layout.divergence(&state.acceleration, i, 1)
        }),
    )?;
    Ok(bytes)
}
fn run(
    case: &str,
    layout: Layout,
    steps: usize,
    path: &Path,
    audit_path: Option<&Path>,
) -> io::Result<()> {
    // Reject existing destinations, including dangling symlinks, before prediction.
    if path.symlink_metadata().is_ok() || audit_path.is_some_and(|p| p.symlink_metadata().is_ok()) {
        return Err(io::Error::other("fresh output and audit paths required"));
    }
    let mut output = new_file(path)?;
    let mut audit = audit_path.map(|p| Audit::new(p, &layout)).transpose()?;
    let mut state = State::new(&layout, case);
    let (launch_factorizations, launch_solves, launch_setup) = layout.initialize(&mut state.psi);
    let mut midpoint = Factor::new(layout.matrix(HALF * HALF));
    let mut endpoint = Factor::new(layout.matrix(0.0));
    let mut pressure = vec![
        0.0;
        if audit.is_some() {
            3 * layout.mask.len()
        } else {
            0
        }
    ];
    let mut bytes = 0;
    for step in 0..=steps {
        if step > 0 {
            state.step(&layout, &mut midpoint, &mut pressure);
            if let Some(a) = &mut audit {
                a.bytes += write_values(&mut a.pressure, pressure.iter().copied())?;
            }
        }
        if let Some(a) = &mut audit {
            a.endpoint(step, &state, &layout)?;
        }
        if step % 4 == 0 {
            bytes += save(&mut state, &layout, &mut endpoint, step, &mut output)?;
        }
    }
    if !state.psi.iter().all(|v| v.is_finite()) {
        return Err(io::Error::other("nonfinite state"));
    }
    output.flush()?;
    drop(output);
    let audit_bytes = match audit {
        Some(a) => a.close()?,
        None => 0,
    };
    let one = layout.mask.iter().filter(|&&d| d == 1).count();
    println!(
        concat!(
            "{{\"cells\":{},\"steps\":{},\"saves\":{},\"coefficients\":{},",
            "\"one_faces\":{},\"cubic_faces\":{},\"factorizations\":{},",
            "\"launch_factorizations\":{},\"launch_solves\":{},\"midpoint_solves\":{},",
            "\"endpoint_solves\":{},\"setup_rhs_solves\":{},\"retries\":0,",
            "\"iterations\":0,\"estimates\":0,\"transfers\":0,\"bytes\":{},\"audit_bytes\":{}}}"
        ),
        layout.mask.len(),
        steps,
        steps / 4 + 1,
        layout.size,
        one,
        layout.mask.len() - one,
        2 + launch_factorizations,
        launch_factorizations,
        launch_solves,
        midpoint.solves,
        endpoint.solves,
        launch_setup + midpoint.setup_rhs_solves + endpoint.setup_rhs_solves,
        bytes,
        audit_bytes
    );
    Ok(())
}
fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !(args.len() == 4 || args.len() == 5) || args[1] != "0" || args[2] != "0" {
        return Err(io::Error::other(
            "expected CASE 0 0 NEW_OUTPUT [NEW_AUDIT_DIRECTORY]",
        ));
    }
    let case = args[0]
        .to_str()
        .ok_or_else(|| io::Error::other("invalid case"))?;
    let (layout, steps) = layout(case).ok_or_else(|| io::Error::other("unknown case"))?;
    let audit = args.get(4).map(PathBuf::from);
    run(case, layout, steps, Path::new(&args[3]), audit.as_deref())
}
