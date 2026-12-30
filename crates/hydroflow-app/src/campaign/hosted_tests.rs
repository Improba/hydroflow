use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use hydroflow_model::manifest::RunState;
use serde_json::json;

use super::*;
use crate::launch::allocate_id;

const DUMMY: &str = include_str!("../../../hydroflow-model/examples/dummy.json");

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let id = allocate_id("hosted-test").unwrap();
        let path = std::env::temp_dir().join(id.as_str());
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn app(&self) -> Application {
        Application::new(&self.0, &self.0.join("absent-runner")).unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bundle(count: usize) -> CampaignBundle {
    let runs: Vec<_> = (0..count)
        .map(|index| json!({"id":format!("entry-{index}"),"study":"base.json"}))
        .collect();
    let campaign = json!({"schema_version":1,"max_parallel":1,"runs":runs});
    let bundle = json!({"campaign":campaign.to_string(),"studies":{"base.json":DUMMY}});
    CampaignBundle::decode(bundle.to_string().as_bytes()).unwrap()
}

#[test]
fn enforces_admission_and_drains_campaign_on_shutdown() {
    let root = Scratch::new();
    let app = root.app();
    let other = root.app();
    assert!(matches!(
        app.launch_campaign(bundle(33)),
        Err(Error::Invalid(_))
    ));
    assert!(!root.0.join(".campaigns").exists());

    let launch_lock = File::create_new(root.0.join(".active/launch.lock")).unwrap();
    launch_lock.lock().unwrap();
    let id = app.launch_campaign(bundle(2)).unwrap();
    let report = app.campaign_result(&id).unwrap();
    assert!(report.runs.iter().all(|row| row.state == RunState::Queued));
    assert!(matches!(
        app.launch_campaign(bundle(2)),
        Err(Error::Conflict(_))
    ));
    assert!(matches!(
        other.launch_campaign(bundle(2)),
        Err(Error::Conflict(_))
    ));

    let stopping = app.clone();
    let shutdown = thread::spawn(move || stopping.stop_campaigns());
    let deadline = Instant::now() + Duration::from_secs(3);
    while !app.hosted.stopping.load(Ordering::Acquire) {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    drop(launch_lock);
    shutdown.join().unwrap();
    let report = other.campaign_result(&id).unwrap();
    assert!(terminal(&report));
    assert_eq!(report.runs[1].state, RunState::Interrupted);
    assert!(report.runs[1].run_id.is_none());
    assert!(
        fs::read_dir(root.0.join(".active"))
            .unwrap()
            .all(|entry| { !entry.unwrap().file_type().unwrap().is_dir() })
    );

    let new_id = other.launch_campaign(bundle(2)).unwrap();
    other.stop_campaigns();
    assert!(terminal(&other.campaign_result(&new_id).unwrap()));
}

#[test]
fn abandoned_nonterminal_report_conflicts() {
    let root = Scratch::new();
    let app = root.app();
    let campaign = bundle(2).prepare().unwrap();
    let (report, _, lease) = app.initialize_campaign(&campaign).unwrap();
    assert!(app.campaign_result(&report.campaign_id).is_ok());
    drop(lease);
    assert!(matches!(
        app.campaign_result(&report.campaign_id),
        Err(Error::Conflict(_))
    ));
}
