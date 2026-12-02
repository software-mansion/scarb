use assert_fs::TempDir;
use assert_fs::prelude::PathChild;
use indoc::{formatdoc, indoc};
use scarb_test_support::command::Scarb;
use scarb_test_support::project_builder::ProjectBuilder;
use scarb_test_support::workspace_builder::WorkspaceBuilder;
use snapbox::Assert;
mod markdown_target;
use markdown_target::MarkdownTargetChecker;

mod json_target;
use json_target::JsonTargetChecker;

/// Strips compilation progress lines (`Compiling …` and `Finished … profile target(s)`) from
/// captured stdout so that tests are not sensitive to the interleaved output produced when doc
/// examples are compiled in parallel.
///
/// `expected_removed` is the number of compilation lines expected to be stripped, asserted to
/// guard against the filter silently matching nothing when the output format changes.
fn without_compilation_lines(stdout: &str, expected_removed: usize) -> String {
    let filtered: Vec<&str> = stdout
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !(trimmed.starts_with("Compiling ")
                || (trimmed.starts_with('[') && trimmed.contains("] Compiling "))
                || (trimmed.starts_with('[') && trimmed.contains("]  Finished "))
                || (trimmed.starts_with("Finished ") && trimmed.contains("profile target(s)")))
        })
        .collect();
    assert_eq!(
        stdout.lines().count() - filtered.len(),
        expected_removed,
        "expected {expected_removed} compilation lines to be removed from stdout"
    );
    filtered.join("\n")
}

const CODE_WITH_RUNNABLE_CODE_BLOCKS: &str = include_str!("code/code_12.cairo");
const CODE_WITH_COMPILE_ERROR: &str = include_str!("code/code_13.cairo");
const CODE_WITH_RUNTIME_ERROR: &str = include_str!("code/code_14.cairo");
const CODE_WITH_MULTIPLE_CODE_BLOCKS_PER_ITEM: &str = include_str!("code/code_15.cairo");
const CODE_WITH_STARKNET_CONTRACT: &str = include_str!("code/code_16.cairo");
const CODE_WITH_COMPILE_FAIL: &str = include_str!("code/code_17.cairo");
const CODE_WITH_SHOULD_PANIC: &str = include_str!("code/code_18.cairo");
const CODE_WITH_REEXPORTED_ITEM: &str = include_str!("code/code_19.cairo");
const EXPECTED_WITH_EMBEDDINGS_PATH: &str = "tests/data/runnable_examples";
const EXPECTED_WITH_EMBEDDINGS_MDX_PATH: &str = "tests/data/runnable_examples_mdx";
const EXPECTED_MULTIPLE_PER_ITEM_PATH: &str = "tests/data/runnable_examples_multiple_per_item";

#[test]
fn supports_runnable_examples() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_RUNNABLE_CODE_BLOCKS)
        .build(&t);

    let output = Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // 2 examples × (1 "Compiling" + 1 "Finished") = 4 lines removed
    let filtered = without_compilation_lines(&String::from_utf8_lossy(&output.stdout), 4);
    Assert::new().eq(
        filtered,
        formatdoc! {r#"
            [..] Running 3 doc examples for `hello_world`
            test hello_world::bar ... ignored
            test hello_world::foo ... ok
            test hello_world::foo_bar ... ok

            test result: ok. 2 passed; 0 failed; 1 ignored
            Saving output to: target/doc/hello_world
            Saving build output to: target/doc/hello_world/book

            Run the following to see the results:[..]
            `mdbook serve target/doc/hello_world`

            Or open the following in your browser:[..]
            `[..]/target/doc/hello_world/book/index.html`"#},
    );

    MarkdownTargetChecker::lenient()
        .actual(t.path().join("target/doc/hello_world").to_str().unwrap())
        .expected(EXPECTED_WITH_EMBEDDINGS_PATH)
        .assert_all_files_match();
}

#[test]
fn supports_runnable_examples_mdx() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_RUNNABLE_CODE_BLOCKS)
        .build(&t);

    let output = Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "mdx"])
        .arg("--disable-remote-linking")
        .current_dir(&t)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // 2 examples × (1 "Compiling" + 1 "Finished") = 4 lines removed
    let filtered = without_compilation_lines(&String::from_utf8_lossy(&output.stdout), 4);
    Assert::new().eq(
        filtered,
        formatdoc! {r#"
            [..] Running 3 doc examples for `hello_world`
            test hello_world::bar ... ignored
            test hello_world::foo ... ok
            test hello_world::foo_bar ... ok

            test result: ok. 2 passed; 0 failed; 1 ignored
            Saving output to: target/doc/hello_world"#},
    );

    MarkdownTargetChecker::lenient()
        .actual(t.path().join("target/doc/hello_world").to_str().unwrap())
        .expected(EXPECTED_WITH_EMBEDDINGS_MDX_PATH)
        .assert_all_files_match();
}

#[test]
fn supports_runnable_examples_json() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_RUNNABLE_CODE_BLOCKS)
        .build(&t);

    let output = Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "json"])
        .current_dir(&t)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // 2 examples × (1 "Compiling" + 1 "Finished") = 4 lines removed
    let filtered = without_compilation_lines(&String::from_utf8_lossy(&output.stdout), 4);
    Assert::new().eq(
        filtered,
        formatdoc! {r#"
            [..] Running 3 doc examples for `hello_world`
            test hello_world::bar ... ignored
            test hello_world::foo ... ok
            test hello_world::foo_bar ... ok

            test result: ok. 2 passed; 0 failed; 1 ignored
            Saving output to: target/doc/output.json"#},
    );

    JsonTargetChecker::default()
        .actual(&t.path().join("target/doc/output.json"))
        .expected("./data/runnable_examples_json.json")
        .assert_files_match();
}

#[test]
fn supports_runnable_examples_multiple_per_item() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_MULTIPLE_CODE_BLOCKS_PER_ITEM)
        .build(&t);

    let output = Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // 2 examples × (1 "Compiling" + 1 "Finished") = 4 lines removed
    let filtered = without_compilation_lines(&String::from_utf8_lossy(&output.stdout), 4);
    Assert::new().eq(
        filtered,
        formatdoc! {r#"
            [..] Running 2 doc examples for `hello_world`
            test hello_world::add (example 1) ... ok
            test hello_world::add (example 2) ... ok

            test result: ok. 2 passed; 0 failed; 0 ignored
            Saving output to: target/doc/hello_world
            Saving build output to: target/doc/hello_world/book

            Run the following to see the results:[..]
            `mdbook serve target/doc/hello_world`

            Or open the following in your browser:[..]
            `[..]/target/doc/hello_world/book/index.html`"#},
    );

    MarkdownTargetChecker::lenient()
        .actual(t.path().join("target/doc/hello_world").to_str().unwrap())
        .expected(EXPECTED_MULTIPLE_PER_ITEM_PATH)
        .assert_all_files_match();
}

#[test]
fn runnable_example_fails_at_compile_time() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_COMPILE_ERROR)
        .build(&t);

    Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .assert()
        .failure()
        .stdout_eq(indoc! {r#"
            [..] Running 1 doc examples for `hello_world`
            [..] Compiling hello_world_example_1 v0.1.0 ([..])
            error[E0006]: Function not found.
             --> [..]lib.cairo[..]
                undefined();
                ^^^^^^^^^

            error: could not compile `hello_world_example_1` due to 1 previous error
            test hello_world::foo ... FAILED

            failures:
                hello_world::foo

            test result: FAILED. 0 passed; 1 failed; 0 ignored
            error: doc tests failed
        "#});
}

#[test]
fn runnable_example_fails_at_runtime() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_RUNTIME_ERROR)
        .build(&t);

    Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .assert()
        .failure()
        .stdout_eq(indoc! {r#"
            [..] Running 1 doc examples for `hello_world`
            [..] Compiling hello_world_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            Panicked with "Runtime error occurred".
            test hello_world::foo ... FAILED

            failures:
                hello_world::foo

            test result: FAILED. 0 passed; 1 failed; 0 ignored
            error: doc tests failed
        "#});
}

#[test]
fn supports_runnable_examples_with_starknet_contract() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .edition("2023_11")
        .manifest_extra(indoc! {r#"
            [lib]
            [[target.starknet-contract]]
        "#})
        .dep_starknet()
        .lib_cairo(CODE_WITH_STARKNET_CONTRACT)
        .build(&t);

    Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .assert()
        .success()
        .stdout_eq(formatdoc! {r#"
            [..] Running 1 doc examples for `hello_world`
            [..] Compiling hello_world_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test hello_world::IBalance ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            Saving output to: target/doc/hello_world
            Saving build output to: target/doc/hello_world/book

            Run the following to see the results:[..]
            `mdbook serve target/doc/hello_world`

            Or open the following in your browser:[..]
            `[..]/target/doc/hello_world/book/index.html`
        "#});
}

#[test]
fn supports_runnable_examples_with_only_starknet_contract_target() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .edition("2023_01")
        .manifest_extra("[[target.starknet-contract]]")
        .dep_starknet()
        .lib_cairo(CODE_WITH_STARKNET_CONTRACT)
        .build(&t);

    Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .assert()
        .success()
        .stdout_eq(indoc! {r#"
            [..] Running 1 doc examples for `hello_world`
            warn: package `hello_world` has no `lib` target defined
            `hello_world` contents cannot be imported in the doc string definition

            warn: hello_world_example_1 v0.1.0 ([..]Scarb.toml) ignoring invalid dependency `hello_world` which is missing a lib or cairo-plugin target
            [..] Compiling hello_world_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test hello_world::IBalance ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            Saving output to: target/doc/hello_world
            Saving build output to: target/doc/hello_world/book

            Run the following to see the results:[..]
            `mdbook serve target/doc/hello_world`

            Or open the following in your browser:[..]
            `[..]/target/doc/hello_world/book/index.html`
        "#});
}

#[test]
fn should_panic() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_SHOULD_PANIC)
        .build(&t);

    let output = Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .output()
        .unwrap();
    assert!(
        !output.status.success(),
        "expected command to fail\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // 2 examples × (1 "Compiling" + 1 "Finished") = 4 lines removed
    let filtered = without_compilation_lines(&String::from_utf8_lossy(&output.stdout), 4);
    Assert::new().eq(
        filtered,
        indoc! {r#"
            [..] Running 2 doc examples for `hello_world`
            test hello_world::is_odd (example 1) ... ok
            error: Test executable succeeded, but it's marked `should_panic`.
            test hello_world::is_odd (example 2) ... FAILED

            failures:
                hello_world::is_odd (example 2)

            test result: FAILED. 1 passed; 1 failed; 0 ignored
            error: doc tests failed"#},
    );
}

#[test]
fn compile_fail() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_COMPILE_FAIL)
        .build(&t);

    let output = Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--build")
        .current_dir(&t)
        .output()
        .unwrap();
    assert!(
        !output.status.success(),
        "expected command to fail\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // example 1 fails to compile (1 "Compiling", no "Finished") + example 2 succeeds (1+1) = 3 lines removed
    let filtered = without_compilation_lines(&String::from_utf8_lossy(&output.stdout), 3);
    Assert::new().eq(
        filtered,
        indoc! {r#"
            [..] Running 2 doc examples for `hello_world`
            error[E2041]: Unexpected argument type. Expected: "i32", found: "bool".
             --> [..]lib.cairo[..]
                is_odd(true);
                       ^^^^

            error: could not compile `hello_world_example_1` due to 1 previous error
            test hello_world::is_odd (example 1) ... ok
            error: Test compiled successfully, but it's marked `compile_fail`.
            test hello_world::is_odd (example 2) ... FAILED

            failures:
                hello_world::is_odd (example 2)

            test result: FAILED. 1 passed; 1 failed; 0 ignored
            error: doc tests failed"#},
    );
}

#[test]
fn runnable_examples_not_duplicated_for_reexported_items() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_REEXPORTED_ITEM)
        .build(&t);

    Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .current_dir(&t)
        .assert()
        .success()
        .stdout_eq(formatdoc! {r#"
            [..] Running 1 doc examples for `hello_world`
            [..] Compiling hello_world_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test hello_world::inner::MyStruct ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            Saving output to: target/doc/hello_world

            Run the following to see the results:[..]
            `mdbook serve target/doc/hello_world`
            (you will need to have mdbook installed)

            Or build html docs by running `scarb doc --build`
        "#});
}

#[test]
fn show_run_output_prints_output_on_success() {
    let t = TempDir::new().unwrap();
    ProjectBuilder::start()
        .name("hello_world")
        .lib_cairo(CODE_WITH_RUNNABLE_CODE_BLOCKS)
        .build(&t);

    let output = Scarb::quick_command()
        .arg("doc")
        .args(["--output-format", "markdown"])
        .arg("--disable-remote-linking")
        .arg("--show-run-output")
        .current_dir(&t)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // 2 examples × (1 "Compiling" + 1 "Finished") = 4 lines removed
    let filtered = without_compilation_lines(&String::from_utf8_lossy(&output.stdout), 4);
    Assert::new().eq(
        filtered,
        formatdoc! {r#"
            [..] Running 3 doc examples for `hello_world`
            test hello_world::bar ... ignored
            foo
            test hello_world::foo ... ok
            foo
            bar
            test hello_world::foo_bar ... ok

            test result: ok. 2 passed; 0 failed; 1 ignored
            Saving output to: target/doc/hello_world

            Run the following to see the results:[..]
            `mdbook serve target/doc/hello_world`
            (you will need to have mdbook installed)

            Or build html docs by running `scarb doc --build`"#},
    );
}

#[test]
fn workspace_with_root_package_includes_it_as_doc_test_dep() {
    let root_dir = TempDir::new().unwrap();
    let pkg_a_dir = root_dir.child("pkg_a");

    let pkg_root = ProjectBuilder::start()
        .name("pkg_root")
        .lib_cairo(indoc! {r#"
            pub fn root_fn() -> u32 {
                42
            }
        "#});

    ProjectBuilder::start()
        .name("pkg_a")
        .lib_cairo(indoc! {r#"
            /// Adds two numbers.
            /// ```cairo,runnable
            /// let _ = pkg_root::root_fn();
            /// add(1_u32, 2_u32);
            /// ```
            pub fn add(a: u32, b: u32) -> u32 {
                a + b
            }
        "#})
        .build(&pkg_a_dir);

    WorkspaceBuilder::start()
        .add_member("pkg_a")
        .package(pkg_root)
        .build(&root_dir);

    Scarb::quick_command()
        .arg("doc")
        .arg("--workspace")
        .arg("--disable-remote-linking")
        .current_dir(&root_dir)
        .assert()
        .success()
        .stdout_eq(formatdoc! {r#"
            [..] Running 1 doc examples for `pkg_a`
            [..] Compiling pkg_a_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test pkg_a::add ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            Saving output to: target/doc

            Run the following to see the results: [..]
            `mdbook serve target/doc`
            (you will need to have mdbook installed)[..]

            Or build html docs by running `scarb doc --build`
        "#});
}

#[test]
fn workspace_with_multiple_packages_each_has_doc_tests() {
    let root_dir = TempDir::new().unwrap();
    let pkg_a_dir = root_dir.child("pkg_a");
    let pkg_b_dir = root_dir.child("pkg_b");

    ProjectBuilder::start()
        .name("pkg_a")
        .lib_cairo(indoc! {r#"
            /// Adds two numbers.
            /// ```cairo,runnable
            /// add(1_u32, 2_u32);
            /// ```
            pub fn add(a: u32, b: u32) -> u32 {
                a + b
            }
        "#})
        .build(&pkg_a_dir);

    ProjectBuilder::start()
        .name("pkg_b")
        .lib_cairo(indoc! {r#"
            /// Doubles a number.
            /// ```cairo,runnable
            /// double(5_u32);
            /// ```
            pub fn double(a: u32) -> u32 {
                a * 2
            }
        "#})
        .build(&pkg_b_dir);

    WorkspaceBuilder::start()
        .add_member("pkg_a")
        .add_member("pkg_b")
        .build(&root_dir);

    Scarb::quick_command()
        .arg("doc")
        .args(["--workspace", "--output-format", "json"])
        .current_dir(&root_dir)
        .assert()
        .success()
        .stdout_eq(formatdoc! {r#"
            [..] Running 1 doc examples for `pkg_a`
            [..] Compiling pkg_a_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test pkg_a::add ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            [..] Running 1 doc examples for `pkg_b`
            [..] Compiling pkg_b_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test pkg_b::double ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            Saving output to: target/doc/output.json
        "#});
}

#[test]
fn runnable_examples_skip_items_reexported_from_other_crates() {
    let root_dir = TempDir::new().unwrap();
    let pkg_a_dir = root_dir.child("pkg_a");
    let pkg_b_dir = root_dir.child("pkg_b");

    ProjectBuilder::start()
        .name("pkg_a")
        .lib_cairo(indoc! {r#"
            /// Adds two numbers.
            /// ```cairo,runnable
            /// add(1_u32, 2_u32);
            /// ```
            pub fn add(a: u32, b: u32) -> u32 {
                a + b
            }
        "#})
        .build(&pkg_a_dir);

    ProjectBuilder::start()
        .name("pkg_b")
        .dep("pkg_a", &pkg_a_dir)
        .lib_cairo(indoc! {r#"
            pub use pkg_a::add;

            /// Doubles a number.
            /// ```cairo,runnable
            /// double(5_u32);
            /// ```
            pub fn double(a: u32) -> u32 {
                a * 2
            }
        "#})
        .build(&pkg_b_dir);

    WorkspaceBuilder::start()
        .add_member("pkg_a")
        .add_member("pkg_b")
        .build(&root_dir);

    Scarb::quick_command()
        .arg("doc")
        .args(["--workspace", "--output-format", "json"])
        .current_dir(&root_dir)
        .assert()
        .success()
        .stdout_eq(formatdoc! {r#"
            [..] Running 1 doc examples for `pkg_a`
            [..] Compiling pkg_a_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test pkg_a::add ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            [..] Running 1 doc examples for `pkg_b`
            [..] Compiling pkg_b_example_1 v0.1.0 ([..])
            [..]  Finished `dev` profile target(s) in [..]
            test pkg_b::double ... ok

            test result: ok. 1 passed; 0 failed; 0 ignored
            Saving output to: target/doc/output.json
        "#});
}
