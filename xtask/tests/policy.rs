use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new(model: &str, engine: &str) -> Self {
        let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "hydroflow-policy-test-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&root).expect("create a fresh workspace fixture");
        let fixture = Self(root);
        fixture.write(
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/hydroflow-model\", \"crates/hydroflow-engine\"]\n",
        );
        fixture.write("deny.toml", include_str!("../../deny.toml"));
        fixture.write("docs/PRODUCT.md", "# Test workspace\n");
        fs::create_dir(fixture.0.join("validation")).unwrap();
        fixture.package(
            "crates/hydroflow-model",
            "hydroflow-model",
            "publish = false",
            model,
        );
        fixture.package(
            "crates/hydroflow-engine",
            "hydroflow-engine",
            "publish = false",
            engine,
        );
        fixture
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn package(&self, path: &str, name: &str, metadata: &str, sections: &str) {
        self.write(
            &format!("{path}/Cargo.toml"),
            &format!(
                "[package]\nname = {name:?}\nversion = \"0.1.0\"\nedition = \"2024\"\n{metadata}\n{sections}"
            ),
        );
        self.write(&format!("{path}/src/lib.rs"), "");
    }

    fn lock(&self) {
        let output = Command::new(env!("CARGO"))
            .current_dir(&self.0)
            .args(["generate-lockfile", "--offline"])
            .output()
            .expect("run cargo generate-lockfile");
        assert!(output.status.success(), "{output:?}");
    }

    fn check(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .env("CARGO", env!("CARGO"))
            .arg("--root")
            .arg(&self.0)
            .args(["--no-git", "policy"])
            .output()
            .expect("run xtask policy")
    }

    fn reject(&self, diagnostics: &[&str]) {
        let output = self.check();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        for expected in diagnostics {
            assert!(stderr.contains(expected), "missing {expected:?}\n{stderr}");
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn accepts_private_workspace_members_and_approved_licence_options() {
    let fixture = Fixture::new(
        "",
        r#"
[dependencies]
hydroflow-model = { path = "../hydroflow-model" }
permissive = { path = "../../vendor/permissive" }
"#,
    );
    fixture.package(
        "vendor/permissive",
        "permissive",
        "license = \"(MIT OR Apache-2.0) AND Unicode-3.0\"",
        r#"
[dependencies]
alternative = { path = "../alternative" }
legacy = { path = "../legacy" }
"#,
    );
    fixture.package(
        "vendor/alternative",
        "alternative",
        "license = \"Unlicense OR MIT\"",
        "",
    );
    fixture.package(
        "vendor/legacy",
        "legacy",
        "license = \"MIT/Apache-2.0\"",
        "",
    );
    fixture.lock();
    let output = fixture.check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn rejects_aliases_through_all_engine_dependency_kinds() {
    let fixture = Fixture::new(
        "",
        r#"
[features]
experimental = ["dep:bridge"]

[dependencies]
bridge = { path = "../../vendor/bridge", optional = true }

[dev-dependencies]
helper = { package = "hydroflow-server", path = "../hydroflow-server" }

[target.'cfg(windows)'.build-dependencies]
other = { package = "numerics", path = "../../vendor/numerics" }
"#,
    );
    fixture.package(
        "vendor/bridge",
        "bridge",
        "license = \"MIT\"",
        "[dependencies]\nexecutor = { package = \"tokio\", path = \"../tokio\" }",
    );
    fixture.package("vendor/tokio", "tokio", "license = \"MIT\"", "");
    fixture.package(
        "crates/hydroflow-server",
        "hydroflow-server",
        "publish = false",
        "",
    );
    fixture.package(
        "vendor/numerics",
        "numerics",
        "license = \"MIT\"\nlinks = \"fixture_native\"",
        "",
    );
    fixture.write("vendor/numerics/build.rs", "fn main() {}\n");
    fixture.lock();
    fixture.reject(&[
        "forbidden engine dependency (async runtime or support library): hydroflow-engine -> bridge -> tokio",
        "forbidden engine dependency (application or interface layer): hydroflow-engine -> hydroflow-server",
        "forbidden engine dependency (native library `fixture_native`): hydroflow-engine -> numerics",
    ]);
}

#[test]
fn rejects_aliased_gpu_backends_without_native_links() {
    let fixture = Fixture::new(
        "",
        r#"
[features]
experimental = ["dep:bridge"]

[dependencies]
bridge = { path = "../../vendor/bridge", optional = true }

[dev-dependencies]
device = { package = "hydroflow-gpu", path = "../hydroflow-gpu" }

[target.'cfg(windows)'.build-dependencies]
bindings = { package = "ash", path = "../../vendor/ash" }
"#,
    );
    fixture.package(
        "vendor/bridge",
        "bridge",
        "license = \"MIT\"",
        r#"
[dependencies]
graphics = { package = "wgpu", path = "../wgpu" }
core = { package = "wgpu-core", path = "../wgpu-core" }
cuda = { package = "cudarc", path = "../cudarc" }
compute = { package = "cubecl_cuda", path = "../cubecl_cuda" }
loader = { package = "vulkan-loader", path = "../vulkan-loader" }
"#,
    );
    for name in [
        "wgpu",
        "wgpu-core",
        "cudarc",
        "cubecl_cuda",
        "vulkan-loader",
        "ash",
    ] {
        fixture.package(&format!("vendor/{name}"), name, "license = \"MIT\"", "");
    }
    fixture.package(
        "crates/hydroflow-gpu",
        "hydroflow-gpu",
        "publish = false",
        "",
    );
    fixture.lock();
    fixture.reject(&[
        "forbidden engine dependency (GPU backend or support library): hydroflow-engine -> bridge -> wgpu\n",
        "forbidden engine dependency (GPU backend or support library): hydroflow-engine -> bridge -> wgpu-core",
        "forbidden engine dependency (GPU backend or support library): hydroflow-engine -> bridge -> cudarc",
        "forbidden engine dependency (GPU backend or support library): hydroflow-engine -> bridge -> cubecl_cuda",
        "forbidden engine dependency (GPU backend or support library): hydroflow-engine -> bridge -> vulkan-loader",
        "forbidden engine dependency (GPU backend or support library): hydroflow-engine -> ash",
        "forbidden engine dependency (GPU backend or support library): hydroflow-engine -> hydroflow-gpu",
    ]);
}

#[test]
fn accepts_a_gpu_backend_outside_the_engine_dependency_graph() {
    let fixture = Fixture::new("", "");
    fixture.write(
        "Cargo.toml",
        r#"
[workspace]
resolver = "3"
members = ["crates/hydroflow-model", "crates/hydroflow-engine", "crates/hydroflow-gpu"]
"#,
    );
    fixture.package(
        "crates/hydroflow-gpu",
        "hydroflow-gpu",
        "publish = false",
        r#"
[dependencies]
hydroflow-engine = { path = "../hydroflow-engine" }
wgpu = { path = "../../vendor/wgpu" }
"#,
    );
    fixture.package("vendor/wgpu", "wgpu", "license = \"MIT\"", "");
    fixture.lock();
    let output = fixture.check();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn checks_actual_model_package_and_source_against_allowlist() {
    let fixture = Fixture::new(
        r#"
[dev-dependencies]
serde = { package = "other", path = "../../vendor/other" }
serialization = { package = "serde", path = "../../vendor/serde" }
"#,
        "",
    );
    fixture.package("vendor/other", "other", "license = \"MIT\"", "");
    fixture.package("vendor/serde", "serde", "license = \"MIT\"", "");
    fixture.lock();
    fixture.reject(&[
        "model dependency `other` is outside the crates.io allowlist",
        "model dependency `serde` is outside the crates.io allowlist",
    ]);
}

#[test]
fn rejects_copyleft_missing_and_ambiguous_transitive_licences() {
    let fixture = Fixture::new(
        "",
        "[dependencies]\nbridge = { path = \"../../vendor/bridge\" }",
    );
    fixture.package(
        "vendor/bridge",
        "bridge",
        "license = \"MIT\"",
        r#"
[dependencies]
copyleft = { path = "../copyleft" }
unknown = { path = "../unknown" }
ambiguous = { path = "../ambiguous" }
unapproved = { path = "../unapproved" }
"#,
    );
    fixture.package(
        "vendor/copyleft",
        "copyleft",
        "license = \"GPL-3.0-only\"",
        "",
    );
    fixture.package(
        "vendor/unknown",
        "unknown",
        "publish = false\nlicense-file = \"LICENCE\"",
        "",
    );
    fixture.write("vendor/unknown/LICENCE", "A custom licence fixture\n");
    fixture.package(
        "vendor/ambiguous",
        "ambiguous",
        "license = \"MIT OR LicenseRef-Unknown\"",
        "",
    );
    fixture.package(
        "vendor/unapproved",
        "unapproved",
        "license = \"MIT AND Unlicense\"",
        "",
    );
    fixture.lock();
    fixture.reject(&[
        "dependency `copyleft` 0.1.0: licence `GPL-3.0-only` rejected",
        "dependency `unknown` 0.1.0: missing SPDX licence declaration",
        "dependency `ambiguous` 0.1.0: licence `MIT OR LicenseRef-Unknown` rejected",
        "dependency `unapproved` 0.1.0: licence `MIT AND Unlicense` has no approved option",
    ]);
}

#[test]
fn rejects_a_stale_lockfile() {
    let fixture = Fixture::new("", "");
    fixture.lock();
    let lock = fixture.0.join("Cargo.lock");
    let original = fs::read(&lock).unwrap();
    fixture.package(
        "crates/hydroflow-engine",
        "hydroflow-engine",
        "publish = false",
        "[dependencies]\nvery-new = { path = \"../../vendor/very-new\" }",
    );
    fixture.package("vendor/very-new", "very-new", "license = \"MIT\"", "");
    fixture.reject(&["cargo metadata failed", "Cargo.lock", "--locked"]);
    assert_eq!(fs::read(lock).unwrap(), original);
}

#[test]
fn compression_and_filesystem_packages_still_require_a_permitted_choice() {
    for (expression, success) in [
        ("0BSD OR MIT OR Apache-2.0", true),
        ("MIT OR Apache-2.0 OR LGPL-2.1-or-later", true),
        ("MIT AND LGPL-2.1-or-later", false),
        ("LGPL-2.1-or-later", false),
        ("Apache-2.0/MIT", true),
        ("Apache-2.0/unknown", false),
        ("MIT OR Zlib OR Apache-2.0", true),
        ("Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT", true),
        ("MIT AND Zlib", false),
        ("0BSD", false),
        ("Apache-2.0 WITH LLVM-exception", false),
        ("Apache-2.0 WITH unknown OR MIT", false),
    ] {
        let fixture = Fixture::new(
            "",
            "[dependencies]\ncodec = { path = \"../../vendor/codec\" }",
        );
        fixture.package(
            "vendor/codec",
            "codec",
            &format!("license = {expression:?}"),
            "",
        );
        fixture.lock();
        let output = fixture.check();
        assert_eq!(output.status.success(), success, "{expression}: {output:?}");
        if !success {
            assert!(String::from_utf8_lossy(&output.stderr).contains(expression));
        }
    }
}

#[test]
fn rejects_local_crate_borrowing_the_scheduler_marker() {
    let fixture = Fixture::new(
        "",
        r#"
[dependencies]
rayon-core = { path = "../../vendor/rayon-core" }
"#,
    );
    fixture.package(
        "vendor/rayon-core",
        "rayon-core",
        "license = \"MIT\"\nlinks = \"rayon-core\"",
        "",
    );
    fixture.write("vendor/rayon-core/build.rs", "fn main() {}");
    fixture.lock();
    fixture.reject(&["native library `rayon-core`"]);
}
