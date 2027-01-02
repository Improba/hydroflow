use std::cell::Cell;
use std::ffi::c_int;
use std::ptr::null_mut;
use std::thread;

use hydroflow_model::hydraulic::{HydraulicStudy, Stop};

use crate::Session;

use super::driver::{Context, call};
use super::ffi::{ContextHandle, Driver};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Fault {
    PartialInitialization,
    DownloadSubmitted,
}

impl Fault {
    fn message(self) -> &'static str {
        match self {
            Self::PartialInitialization => "injected CUDA setup failure after pinned allocation",
            Self::DownloadSubmitted => "injected CUDA step failure after download submission",
        }
    }
}

thread_local! {
    static FAULT: Cell<Option<Fault>> = const { Cell::new(None) };
    static DESTRUCTIONS: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    static FAILED_STEP_SYNCS: Cell<usize> = const { Cell::new(0) };
}

fn inject<T>(fault: Fault, action: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            FAULT.set(None);
        }
    }

    assert!(FAULT.replace(Some(fault)).is_none());
    let _reset = Reset;
    let result = action();
    assert!(FAULT.get().is_none(), "test did not reach the fault");
    result
}

pub(super) fn fail_at(fault: Fault) -> Result<(), String> {
    if FAULT.get() == Some(fault) {
        FAULT.set(None);
        return Err(fault.message().into());
    }
    Ok(())
}

pub(super) fn record_destruction(status: c_int) {
    let (ok, failed) = DESTRUCTIONS.get();
    DESTRUCTIONS.set((
        ok + usize::from(status == 0),
        failed + usize::from(status != 0),
    ));
}

pub(super) fn record_failed_step_sync(
    submitted: &Result<(), String>,
    completed: &Result<(), String>,
) {
    if submitted.is_err() && completed.is_ok() {
        FAILED_STEP_SYNCS.set(FAILED_STEP_SYNCS.get() + 1);
    }
}

fn current(api: &Driver) -> ContextHandle {
    let mut handle = null_mut();
    // SAFETY: The driver's current-context query writes a single handle.
    call!(api, cuCtxGetCurrent(&mut handle)).unwrap();
    handle
}

fn with_anchor(test: impl FnOnce(&Driver, ContextHandle)) {
    let (api, ordinal, _) = Driver::open_device(1).unwrap();
    let previous = current(&api);
    let anchor = Context::new(api, ordinal).unwrap();
    assert_eq!(current(&anchor.api), previous);
    anchor
        .with_current(|| {
            let handle = current(&anchor.api);
            assert!(!handle.is_null());
            assert_ne!(handle, previous);
            test(&anchor.api, handle);
            assert_eq!(current(&anchor.api), handle);
            Ok(())
        })
        .unwrap();
    assert_eq!(current(&anchor.api), previous);
}

fn study(depth: f64) -> HydraulicStudy {
    let n = 19 * 11;
    HydraulicStudy {
        schema_version: 1,
        nx: 19,
        ny: 11,
        dx: 1.0,
        dy: 1.0,
        gravity: 9.81,
        cfl: 0.45,
        dry_depth: 1e-6,
        bed: vec![0.0; n],
        h: vec![depth; n],
        qx: vec![0.0; n],
        qy: vec![0.0; n],
        manning: None,
        scheme: None,
        boundaries: None,
        structures: vec![],
        division: None,
        stop: Stop::Time(0.01),
    }
}

fn run_interval(session: &mut Session<'_>, depth: f64, launches: u64) {
    let mut visited = Vec::new();
    let report = session
        .run(
            |_, _| true,
            |step, _, h, qx, qy, _| {
                assert!(h.iter().all(|&value| value == depth));
                assert!(qx.iter().chain(qy).all(|&value| value == 0.0));
                visited.push(step);
                Ok(true)
            },
        )
        .unwrap();
    assert!(report.completed);
    assert_eq!(visited, [0, 1]);
    assert_eq!(report.stats["launch_count"].as_u64(), Some(launches));
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn partial_initialization_releases_resources_and_restores_context() {
    with_anchor(|api, anchor| {
        let fixture = study(1.0);
        let before = DESTRUCTIONS.get();
        let error = inject(Fault::PartialInitialization, || {
            Session::new(&fixture, None, None)
        })
        .err()
        .expect("setup should fail after partial initialization");
        assert_eq!(error, Fault::PartialInitialization.message());
        assert_eq!(DESTRUCTIONS.get(), (before.0 + 1, before.1));
        assert_eq!(current(api), anchor);

        let mut session = Session::new(&fixture, None, None).unwrap();
        run_interval(&mut session, 1.0, 1);
        assert_eq!(current(api), anchor);
        drop(session);
        assert_eq!(DESTRUCTIONS.get(), (before.0 + 2, before.1));
    });
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn submission_error_drains_dma_and_invalidates_the_session() {
    with_anchor(|api, anchor| {
        let fixture = study(1.0);
        let before = DESTRUCTIONS.get();
        let mut session = Session::new(&fixture, None, None).unwrap();
        let syncs = FAILED_STEP_SYNCS.get();
        let mut visited = Vec::new();
        let error = inject(Fault::DownloadSubmitted, || {
            session.run(
                |_, _| true,
                |step, _, _, _, _, _| {
                    visited.push(step);
                    Ok(true)
                },
            )
        })
        .unwrap_err();
        assert!(
            error.contains(Fault::DownloadSubmitted.message()),
            "{error}"
        );
        assert_eq!(visited, [0]);
        assert_eq!(FAILED_STEP_SYNCS.get(), syncs + 1);
        assert_eq!(current(api), anchor);
        assert_eq!(
            session
                .run(
                    |_, _| true,
                    |_, _, _, _, _, _| panic!("invalid session published state")
                )
                .unwrap_err(),
            "this interval was already run",
        );
        assert!(session.continue_closed(0.01).is_err());
        drop(session);
        assert_eq!(DESTRUCTIONS.get(), (before.0 + 1, before.1));
        assert_eq!(current(api), anchor);
    });
}

#[test]
#[ignore = "requires an accessible CUDA device and NVRTC"]
fn interleaved_sessions_restore_another_context_and_move_between_threads() {
    with_anchor(|api, anchor| {
        let fixture = study(1.0);
        let other_fixture = study(2.0);
        let before = DESTRUCTIONS.get();
        let mut first = Session::new(&fixture, None, None).unwrap();
        assert_eq!(current(api), anchor);
        let mut second = Session::new(&other_fixture, None, None).unwrap();
        assert_eq!(current(api), anchor);

        run_interval(&mut first, 1.0, 1);
        assert_eq!(current(api), anchor);
        run_interval(&mut second, 2.0, 1);
        assert_eq!(current(api), anchor);

        first.continue_closed(0.01).unwrap();
        thread::scope(|scope| {
            scope
                .spawn(move || {
                    let worker_api = Driver::load(c"libcuda.so.1").unwrap();
                    assert!(current(&worker_api).is_null());
                    run_interval(&mut first, 1.0, 2);
                    assert!(current(&worker_api).is_null());
                    let before = DESTRUCTIONS.get();
                    drop(first);
                    assert_eq!(DESTRUCTIONS.get(), (before.0 + 1, before.1));
                    assert!(current(&worker_api).is_null());
                })
                .join()
                .unwrap();
        });
        assert_eq!(current(api), anchor);

        second.continue_closed(0.01).unwrap();
        run_interval(&mut second, 2.0, 2);
        assert_eq!(current(api), anchor);
        drop(second);
        assert_eq!(current(api), anchor);

        drop(Session::new(&fixture, None, None).unwrap());
        assert_eq!(DESTRUCTIONS.get(), (before.0 + 2, before.1));
        assert_eq!(current(api), anchor);
    });
}
