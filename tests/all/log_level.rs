use crate::utils;
use assert_cmd::prelude::*;
use predicates::boolean::PredicateBooleanExt;
use predicates::prelude::predicate::str::contains;
use predicates::reflection::PredicateReflection;
use predicates::Predicate;
use wasm_pack::emoji;

const BINDINGS_PROGRESS: &str =
    "[INFO]: Cargo compilation finished; generating WebAssembly bindings...";

fn matches_info() -> impl Predicate<str> + PredicateReflection {
    contains(format!("[INFO]: {}Checking for the Wasm target...", emoji::TARGET))
        .and(contains(format!("[INFO]: {}Compiling to Wasm...", emoji::CYCLONE)))
        .and(contains("[INFO]: License key is set in Cargo.toml but no LICENSE file(s) were found; Please add the LICENSE file(s) to your project directory"))
        .and(contains("[INFO]: Optimizing wasm binaries with `wasm-opt`..."))
        .and(contains(format!("[INFO]: {} Done in ", emoji::SPARKLE)))
        .and(contains(format!("[INFO]: {} Your wasm pkg is ready to publish at ", emoji::PACKAGE)))
}

fn matches_cargo() -> impl Predicate<str> + PredicateReflection {
    contains("Finished release [optimized] target(s) in ").or(contains(
        "Finished `release` profile [optimized] target(s) in ",
    ))
}

#[test]
fn quiet() {
    utils::fixture::Fixture::new()
        .cargo_toml("js-hello-world")
        .hello_world_src_lib()
        .wasm_pack()
        .arg("--quiet")
        .arg("build")
        .assert()
        .success()
        .stdout("")
        .stderr("");
}

#[test]
fn log_level_info() {
    let assert = utils::fixture::Fixture::new()
        .cargo_toml("js-hello-world")
        .hello_world_src_lib()
        .wasm_pack()
        .arg("--log-level")
        .arg("info")
        .arg("build")
        .assert()
        .success()
        .stdout("")
        .stderr(matches_cargo().and(matches_info()));

    let stderr = std::str::from_utf8(&assert.get_output().stderr).unwrap();
    let (compilation, packaging) = stderr.split_once(BINDINGS_PROGRESS).unwrap_or_else(|| {
        panic!("missing the transition from Cargo to bindings generation:\n{stderr}")
    });
    assert!(matches_cargo().eval(compilation));
    let (_, after_optimization_starts) = packaging
        .split_once("Optimizing wasm binaries with `wasm-opt`...")
        .unwrap();
    assert!(after_optimization_starts.contains("Your wasm pkg is ready to publish"));
}

#[test]
fn build_progress_without_wasm_opt() {
    utils::fixture::Fixture::new()
        .cargo_toml("js-hello-world")
        .hello_world_src_lib()
        .wasm_pack()
        .args(["build", "--no-opt"])
        .assert()
        .success()
        .stderr(
            contains(BINDINGS_PROGRESS)
                .and(contains("Optimizing wasm binaries with `wasm-opt`").not())
                .and(contains("Your wasm pkg is ready to publish")),
        );
}

#[test]
fn failed_compilation_does_not_report_bindings_progress() {
    utils::fixture::Fixture::new()
        .cargo_toml("failed-compilation")
        .file("src/lib.rs", r#"compile_error!("test compilation error");"#)
        .wasm_pack()
        .arg("build")
        .assert()
        .failure()
        .stderr(
            contains("error: test compilation error")
                .and(contains(BINDINGS_PROGRESS).not())
                .and(contains("Your wasm pkg is ready to publish").not()),
        );
}

#[test]
fn log_level_warn() {
    utils::fixture::Fixture::new()
        .cargo_toml("js-hello-world")
        .hello_world_src_lib()
        .wasm_pack()
        .arg("--log-level")
        .arg("warn")
        .arg("build")
        .assert()
        .success()
        .stdout("")
        .stderr(matches_cargo().and(matches_info().not()));
}

#[test]
fn log_level_error() {
    utils::fixture::Fixture::new()
        .cargo_toml("js-hello-world")
        .hello_world_src_lib()
        .wasm_pack()
        .arg("--log-level")
        .arg("error")
        .arg("build")
        .assert()
        .success()
        .stdout("")
        .stderr(matches_cargo().and(matches_info().not()));
}
