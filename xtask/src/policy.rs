//! Dependency and licence checks over the locked workspace graph.

mod license;

use serde::Deserialize;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MODEL: &str = "hydroflow-model";
const ENGINE: &str = "hydroflow-engine";
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";
const MODEL_ALLOWLIST: &[&str] = &["libm", "schemars", "serde", "serde_json"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    licenses: Licenses,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Licenses {
    allow: Vec<String>,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_members: HashSet<String>,
    workspace_root: PathBuf,
    resolve: Resolve,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    license: Option<String>,
    links: Option<String>,
    manifest_path: PathBuf,
    publish: Option<Vec<String>>,
    source: Option<String>,
}

#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    dependencies: Vec<String>,
}

pub fn run(root: &Path) -> Result<u8, String> {
    let config = fs::read_to_string(root.join("deny.toml"))
        .map_err(|error| format!("cannot read deny.toml ({error})"))?;
    let config: Config =
        toml::from_str(&config).map_err(|error| format!("invalid deny.toml ({error})"))?;
    let metadata = metadata(root)?;
    let problems = metadata.check(&config.licenses.allow)?;
    if problems.is_empty() {
        println!(
            "xtask policy checked dependency boundaries and licences for {} packages",
            metadata.packages.len()
        );
        return Ok(0);
    }
    for problem in problems {
        eprintln!("xtask policy: {problem}");
    }
    Ok(1)
}

fn metadata(root: &Path) -> Result<Metadata, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    // Include all platforms and workspace features, including dev and build edges.
    let output = Command::new(cargo)
        .current_dir(root)
        .args([
            "metadata",
            "--format-version=1",
            "--locked",
            "--offline",
            "--all-features",
            "--manifest-path",
            "Cargo.toml",
        ])
        .output()
        .map_err(|error| format!("cannot run cargo metadata ({error})"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let metadata: Metadata = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("invalid cargo metadata ({error})"))?;
    if metadata.workspace_root != root {
        return Err("cargo metadata resolved a different workspace root".into());
    }
    Ok(metadata)
}

impl Metadata {
    fn check(&self, allowed: &[String]) -> Result<Vec<String>, String> {
        let graph = Graph::new(self);
        let model = self
            .member(MODEL)
            .ok_or_else(|| format!("missing workspace member `{MODEL}`"))?;
        let mut problems = Vec::new();
        for dependency in graph.dependencies(model)? {
            if !MODEL_ALLOWLIST.contains(&dependency.name.as_str())
                || dependency.source.as_deref() != Some(CRATES_IO)
            {
                problems.push(format!(
                    "model dependency `{}` is outside the crates.io allowlist ({})",
                    dependency.name,
                    MODEL_ALLOWLIST.join(", ")
                ));
            }
        }
        if let Some(engine) = self.member(ENGINE) {
            graph.check_engine(engine, &mut problems)?;
        } else if self
            .workspace_root
            .join(format!("crates/{ENGINE}/Cargo.toml"))
            .is_file()
        {
            return Err(format!("missing workspace member `{ENGINE}`"));
        }
        for package in &self.packages {
            if !self.is_first_party(package)
                && let Err(reason) = license::check(package.license.as_deref(), allowed)
            {
                problems.push(format!(
                    "dependency `{}` {}: {reason}",
                    package.name, package.version
                ));
            }
        }
        Ok(problems)
    }

    fn member(&self, name: &str) -> Option<&Package> {
        self.packages
            .iter()
            .find(|package| package.name == name && self.workspace_members.contains(&package.id))
    }

    fn is_first_party(&self, package: &Package) -> bool {
        // Cargo can automatically enrol in-tree path dependencies in the workspace.
        let manifest = if package.name == "xtask" {
            self.workspace_root.join("xtask/Cargo.toml")
        } else if package.name.starts_with("hydroflow-") {
            self.workspace_root
                .join(format!("crates/{}/Cargo.toml", package.name))
        } else {
            return false;
        };
        package.source.is_none()
            && package.publish.as_ref().is_some_and(Vec::is_empty)
            && self.workspace_members.contains(&package.id)
            && package.manifest_path == manifest
    }
}

struct Graph<'a> {
    packages: HashMap<&'a str, &'a Package>,
    nodes: HashMap<&'a str, &'a Node>,
}

impl<'a> Graph<'a> {
    fn new(metadata: &'a Metadata) -> Self {
        Self {
            packages: metadata
                .packages
                .iter()
                .map(|package| (package.id.as_str(), package))
                .collect(),
            nodes: metadata
                .resolve
                .nodes
                .iter()
                .map(|node| (node.id.as_str(), node))
                .collect(),
        }
    }

    fn dependencies(&self, package: &Package) -> Result<Vec<&'a Package>, String> {
        let node = self
            .nodes
            .get(package.id.as_str())
            .ok_or_else(|| format!("missing resolve node for `{}`", package.id))?;
        // Resolve package IDs rather than relying on manifest aliases.
        node.dependencies
            .iter()
            .map(|id| {
                self.packages
                    .get(id.as_str())
                    .copied()
                    .ok_or_else(|| format!("missing metadata for dependency `{id}`"))
            })
            .collect()
    }

    fn check_engine(&self, engine: &'a Package, problems: &mut Vec<String>) -> Result<(), String> {
        let mut visited = HashSet::from([engine.id.as_str()]);
        let mut queue = VecDeque::from([(engine, engine.name.clone())]);
        while let Some((package, path)) = queue.pop_front() {
            if let Some(reason) = engine_violation(package) {
                problems.push(format!("forbidden engine dependency ({reason}): {path}"));
            }
            for dependency in self.dependencies(package)? {
                if visited.insert(dependency.id.as_str()) {
                    queue.push_back((dependency, format!("{path} -> {}", dependency.name)));
                }
            }
        }
        Ok(())
    }
}

// This exact crates.io release uses links to prevent two copies of its
// scheduler. Its audited build script emits only a rerun-if-changed line.
// A changed manifest or build script requires a new review.
fn singleton_scheduler(package: &Package) -> bool {
    if package.name != "rayon-core"
        || package.version != "1.13.0"
        || package.source.as_deref() != Some(CRATES_IO)
        || package.links.as_deref() != Some("rayon-core")
    {
        return false;
    }
    let matches = |file: &Path, digest: &str| {
        fs::read(file).is_ok_and(|bytes| crate::execution::sha256(&bytes) == digest)
    };
    matches(
        &package.manifest_path,
        "ab50ad4709436f6bda04e5345444f1197b1eda2bd3b49f9412c0cb318111b5a2",
    ) && matches(
        &package.manifest_path.with_file_name("build.rs"),
        "fa31cb198b772600d100a7c403ddedccef637d2e6b2da431fa7f02ca41307fc6",
    )
}

fn engine_violation(package: &Package) -> Option<String> {
    let name = package.name.replace('_', "-");
    if let Some(links) = &package.links
        && !singleton_scheduler(package)
    {
        return Some(format!("native library `{links}`"));
    }
    if name.ends_with("-sys")
        || matches!(
            name.as_str(),
            "bindgen" | "cc" | "cmake" | "cxx" | "cxx-build" | "pkg-config" | "vcpkg"
        )
    {
        return Some("native library or build tooling".into());
    }
    let has_family = |families: &[&str]| {
        families.iter().any(|family| {
            name == *family
                || name
                    .strip_prefix(family)
                    .is_some_and(|suffix| suffix.starts_with('-'))
        })
    };
    if has_family(&["wgpu", "cudarc", "cubecl", "vulkan", "ash", "hydroflow-gpu"]) {
        return Some("GPU backend or support library".into());
    }
    if has_family(&[
        "async",
        "futures",
        "mio",
        "polling",
        "smol",
        "tokio",
        "wasm-bindgen-futures",
    ]) {
        return Some("async runtime or support library".into());
    }
    if name == "hydroflow-geo" {
        return Some("terrain import layer".into());
    }
    if has_family(&[
        "actix", "axum", "http", "hyper", "reqwest", "rmcp", "rocket", "tauri", "tide", "tonic",
        "tower", "warp",
    ]) || matches!(
        name.as_str(),
        "hydroflow-api"
            | "hydroflow-app"
            | "hydroflow-cli"
            | "hydroflow-front"
            | "hydroflow-mcp"
            | "hydroflow-server"
            | "hydroflow-store"
            | "hydroflow-ui"
            | "xtask"
    ) {
        return Some("application or interface layer".into());
    }
    None
}
