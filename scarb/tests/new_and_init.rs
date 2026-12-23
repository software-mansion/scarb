use snapbox::Data;
use std::fs;

use assert_fs::prelude::*;
use indoc::indoc;
use itertools::Itertools;
use predicates::prelude::*;
use toml::{Table, Value};

use scarb::core::TomlManifest;
use scarb_metadata::Metadata;
use scarb_test_support::command::{CommandExt, Scarb};
use scarb_test_support::filesystem::path_with_temp_dir;
use scarb_test_support::fsx::AssertFsUtf8Ext;

#[test]
fn new_simple() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("hello")
        .current_dir(&pt)
        .assert()
        .success();

    let t = pt.child("hello");
    assert!(t.is_dir());
    assert!(t.child("Scarb.toml").is_file());
    assert!(t.child("src/lib.cairo").is_file());
    assert!(t.child("src/hello_world.cairo").is_file());
    assert!(t.child(".gitignore").is_file());
    assert!(t.child(".git").is_dir());

    let toml_manifest = TomlManifest::read_from_path(t.child("Scarb.toml").utf8_path()).unwrap();
    assert_eq!(toml_manifest.package.unwrap().name.as_str(), "hello");

    Scarb::quick_command()
        .arg("build")
        .current_dir(&t)
        .assert()
        .success();

    t.child("target/dev/hello.executable.json")
        .assert(predicates::str::is_empty().not());
}

#[test]
fn new_simple_without_vcs() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("hello")
        .arg("--no-vcs")
        .current_dir(&pt)
        .assert()
        .success();

    let t = pt.child("hello");
    assert!(t.is_dir());
    assert!(t.child("Scarb.toml").is_file());
    assert!(t.child("src/lib.cairo").is_file());
    assert!(t.child("src/hello_world.cairo").is_file());
    assert!(!t.child(".gitignore").exists());
    assert!(!t.child(".git").exists());
}

#[test]
fn init_simple() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("hello");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .arg("init")
        .current_dir(&t)
        .assert()
        .success();

    assert!(t.is_dir());
    assert!(t.child("Scarb.toml").is_file());
    assert!(t.child("src/lib.cairo").is_file());
    assert!(t.child("src/hello_world.cairo").is_file());
    assert!(t.child(".gitignore").is_file());
    assert!(t.child(".git").is_dir());

    let toml_manifest = TomlManifest::read_from_path(t.child("Scarb.toml").utf8_path()).unwrap();
    assert_eq!(toml_manifest.package.unwrap().name.as_str(), "hello");

    Scarb::quick_command()
        .arg("build")
        .current_dir(&t)
        .assert()
        .success();

    t.child("target/dev/hello.executable.json")
        .assert(predicates::str::is_empty().not());
}

#[test]
fn init_simple_without_vcs() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("hello");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .arg("init")
        .arg("--no-vcs")
        .current_dir(&t)
        .assert()
        .success();

    assert!(t.is_dir());
    assert!(t.child("Scarb.toml").is_file());
    assert!(t.child("src/lib.cairo").is_file());
    assert!(t.child("src/hello_world.cairo").is_file());
    assert!(!t.child(".gitignore").exists());
    assert!(!t.child(".git").exists());
}

#[test]
fn new_no_path_arg() {
    Scarb::quick_command()
        .arg("new")
        .assert()
        .failure()
        .stdout_eq(Data::from("").raw())
        .stderr_eq(indoc! {r#"
            error: the following required arguments were not provided:
              <PATH>

            Usage: scarb[..] new [..] <PATH>

            For more information, try '--help'.
        "#});
}

#[test]
fn new_existing() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("hello");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("hello")
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(
            Data::from(indoc! {r#"
            error: destination `hello` already exists
            help: use `scarb init` to initialize the directory
        "#})
            .raw(),
        );
}

#[test]
fn new_interactive_not_in_terminal() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("hello")
        .env_remove("SCARB_INIT_TEST_RUNNER")
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(
            Data::from(indoc! {r"
            error: you are not running in terminal
            help: please provide the --test-runner flag
        "})
            .raw(),
        );
}

#[test]
fn init_interactive_not_in_terminal() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("hello");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .arg("init")
        .env_remove("SCARB_INIT_TEST_RUNNER")
        .current_dir(&t)
        .assert()
        .failure()
        .stdout_eq(
            Data::from(indoc! {r"
            error: you are not running in terminal
            help: please provide the --test-runner flag
        "})
            .raw(),
        );
}

#[test]
fn issue_148() {
    let pt = assert_fs::TempDir::new().unwrap();

    let output = Scarb::quick_command()
        .arg("--json")
        .arg("new")
        .arg("hello")
        .current_dir(&pt)
        .output()
        .expect("Failed to spawn command");

    if !output.stdout.is_empty() {
        let parsed: Table = serde_json::de::from_slice(&output.stdout).unwrap();

        for (_, value) in parsed {
            if let Value::String(s) = value {
                assert!(!s.contains(
                    "compiling this new package may not work due to invalid workspace configuration"
                ));
            }
        }
    }

    let t = pt.child("hello");
    assert!(t.is_dir());
}

#[test]
fn invalid_package_name() {
    let pt = assert_fs::TempDir::new().unwrap();
    Scarb::quick_command()
        .arg("new")
        .arg("a-b")
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(Data::from(indoc! {r#"
            error: invalid character `-` in package name: `a-b`, characters must be ASCII lowercase letters, ASCII numbers or underscore
        "#}).raw());
    Scarb::quick_command()
        .arg("new")
        .arg("a_B")
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(
            Data::from(indoc! {r#"
            error: invalid package name: `a_B`
            note: usage of ASCII uppercase letters in the package name has been disallowed
            help: change package name to: a_b
        "#})
            .raw(),
        );
}

#[test]
fn keyword_name() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("as")
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(Data::from(indoc! {r#"
            error: the name `as` cannot be used as a package name, names cannot use Cairo keywords see the full list at https://starknet.io/cairo-book/appendix-01-keywords.html
        "#}).raw());
    Scarb::quick_command()
        .arg("new")
        .arg("loop")
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(Data::from(indoc! {r#"
            error: the name `loop` cannot be used as a package name, names cannot use Cairo keywords see the full list at https://starknet.io/cairo-book/appendix-01-keywords.html
        "#}).raw());
}

#[test]
fn internal_name() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("core")
        .current_dir(&pt)
        .assert()
        .success();
}

#[cfg(unix)]
#[test]
fn windows_test() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("con")
        .current_dir(&pt)
        .assert()
        .success();
}

#[cfg(windows)]
#[test]
fn windows_test() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("con")
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(
            Data::from("error: cannot use name `con`, it is a Windows reserved filename\n").raw(),
        );
}

#[test]
fn new_explicit_project_name() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("hello")
        .arg("--name")
        .arg("world")
        .current_dir(&pt)
        .assert()
        .success();

    let t = pt.child("hello");

    let toml_manifest = TomlManifest::read_from_path(t.child("Scarb.toml").utf8_path()).unwrap();
    assert_eq!(toml_manifest.package.unwrap().name.as_str(), "world");
}

#[test]
fn init_existing_manifest() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("hello");
    t.create_dir_all().unwrap();

    t.child("Scarb.toml").write_str("Scarb is great!").unwrap();

    Scarb::quick_command()
        .arg("init")
        .current_dir(&t)
        .assert()
        .failure()
        .stdout_eq(
            Data::from(indoc! {r#"
            error: `scarb init` cannot be run on existing Scarb packages
        "#})
            .raw(),
        );
}

#[test]
fn init_existing_source() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("hello");
    t.create_dir_all().unwrap();

    let src = t.child("src/lib.cairo");
    src.write_str("Scarb is great!").unwrap();

    Scarb::quick_command()
        .arg("init")
        .current_dir(&t)
        .assert()
        .success();

    assert_eq!(fs::read_to_string(src).unwrap(), "Scarb is great!");
}

#[test]
fn init_does_not_overwrite_gitignore() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("hello");
    t.create_dir_all().unwrap();
    t.child(".gitignore").write_str("examples\n").unwrap();

    Scarb::quick_command()
        .arg("init")
        .current_dir(&t)
        .assert()
        .success();

    assert_eq!(
        &fs::read_to_string(t.child(".gitignore").path()).unwrap(),
        "examples\n"
    );
}

#[test]
fn init_incorrect_name() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("a_B");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .arg("init")
        .current_dir(&t)
        .assert()
        .failure()
        .stdout_eq(
            Data::from(indoc! {r#"
            error: invalid package name: `a_B`
            note: usage of ASCII uppercase letters in the package name has been disallowed
            help: change package name to: a_b
        "#})
            .raw(),
        );
}

#[test]
fn init_keyword_name() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("loop");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .arg("init")
        .current_dir(&t)
        .assert()
        .failure()
        .stdout_eq(Data::from(indoc! {r#"
            error: the name `loop` cannot be used as a package name, names cannot use Cairo keywords see the full list at https://starknet.io/cairo-book/appendix-01-keywords.html
        "#}).raw());
}

#[test]
fn init_core_name() {
    let pt = assert_fs::TempDir::new().unwrap();
    let t = pt.child("starknet");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .arg("init")
        .current_dir(&t)
        .assert()
        .success();
}

#[test]
fn new_with_test_runner_none() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("hello")
        .arg("--test-runner")
        .arg("none")
        .current_dir(&pt)
        .assert()
        .success();

    let t = pt.child("hello");
    let toml_content = std::fs::read_to_string(t.child("Scarb.toml").path()).unwrap();
    assert!(!toml_content.contains("cairo_test"));
    assert!(!toml_content.contains("[dev-dependencies]"));
}

#[test]
fn new_with_starknet_foundry_without_snforge_binary() {
    let pt = assert_fs::TempDir::new().unwrap();

    Scarb::quick_command()
        .arg("new")
        .arg("hello")
        .arg("--test-runner")
        .arg("starknet-foundry")
        .env("PATH", path_with_temp_dir(&pt))
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(indoc! {r#"
            error: failed to create package `hello` at: hello

            Caused by:
                snforge binary not found
                
                Starknet Foundry needs to be installed to set up a project with snforge.
                
                To install snforge, please visit:
                https://foundry-rs.github.io/starknet-foundry/getting-started/installation.html
                
                Alternatively, you can manually add snforge to an existing project by following:
                https://foundry-rs.github.io/starknet-foundry/getting-started/first-steps.html#using-snforge-with-existing-scarb-projects
                
                You can also create a project without a test runner using the `--test-runner none` flag.
        "#});
}

#[test]
fn new_adds_package_to_workspace_members() {
    let pt = assert_fs::TempDir::new().unwrap();
    pt.child("Scarb.toml")
        .write_str(indoc! {r#"
            [workspace]
            members = [
                "first",
            ]

            [workspace.package]
            version = "0.1.0"
        "#})
        .unwrap();
    Scarb::quick_command()
        .args(["new", "first", "--no-vcs"])
        .env("SCARB_INIT_EMPTY", "true")
        .current_dir(&pt)
        .assert()
        .success();

    Scarb::quick_command()
        .args(["new", "crates/second", "--no-vcs"])
        .env("SCARB_INIT_EMPTY", "true")
        .current_dir(&pt)
        .assert()
        .success()
        .stdout_eq(indoc! {r#"
            [..]Adding `second` as member of workspace at `[..]`
            Created `second` package.
        "#});

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        indoc! {r#"
            [workspace]
            members = [
                "first",
                "crates/second",
            ]

            [workspace.package]
            version = "0.1.0"
        "#}
    );

    let metadata = Scarb::quick_command()
        .args(["--json", "metadata", "--format-version=1"])
        .current_dir(&pt)
        .stdout_json::<Metadata>();
    let members = metadata
        .workspace
        .members
        .iter()
        .map(|id| id.repr.split_whitespace().next().unwrap().to_string())
        .sorted()
        .collect::<Vec<_>>();
    assert_eq!(members, vec!["first", "second"]);
}

#[test]
fn init_adds_package_to_workspace_members() {
    let pt = assert_fs::TempDir::new().unwrap();
    pt.child("Scarb.toml")
        .write_str(indoc! {r#"
            [workspace]
            members = ["first"]
        "#})
        .unwrap();
    let t = pt.child("second");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .args(["init", "--no-vcs"])
        .env("SCARB_INIT_EMPTY", "true")
        .current_dir(&t)
        .assert()
        .success()
        .stdout_eq(indoc! {r#"
            [..]Adding `second` as member of workspace at `[..]`
            Created package.
        "#});

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        indoc! {r#"
            [workspace]
            members = ["first", "second"]
        "#}
    );
}

#[test]
fn new_does_not_add_package_matched_by_workspace_glob() {
    let pt = assert_fs::TempDir::new().unwrap();
    let manifest = indoc! {r#"
        [workspace]
        members = ["crates/*"]
    "#};
    pt.child("Scarb.toml").write_str(manifest).unwrap();

    Scarb::quick_command()
        .args(["new", "crates/hello", "--no-vcs"])
        .env("SCARB_INIT_EMPTY", "true")
        .current_dir(&pt)
        .assert()
        .success()
        .stdout_eq(indoc! {r#"
            Created `hello` package.
        "#});

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        manifest
    );
}

#[test]
fn new_does_not_add_package_matched_by_non_normalized_member_paths() {
    let pt = assert_fs::TempDir::new().unwrap();
    let manifest = indoc! {r#"
        [workspace]
        members = ["./second", "third/"]
    "#};
    pt.child("Scarb.toml").write_str(manifest).unwrap();

    for name in ["second", "third"] {
        Scarb::quick_command()
            .args(["new", name, "--no-vcs"])
            .env("SCARB_INIT_EMPTY", "true")
            .current_dir(&pt)
            .assert()
            .success()
            .stdout_eq(format!("Created `{name}` package.\n"));
    }

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        manifest
    );
}

#[test]
fn new_adds_package_nested_deeper_than_workspace_glob() {
    let pt = assert_fs::TempDir::new().unwrap();
    pt.child("Scarb.toml")
        .write_str(indoc! {r#"
            [workspace]
            members = ["crates/*"]
        "#})
        .unwrap();

    Scarb::quick_command()
        .args(["new", "crates/foo/bar", "--no-vcs"])
        .env("SCARB_INIT_EMPTY", "true")
        .current_dir(&pt)
        .assert()
        .success();

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        indoc! {r#"
            [workspace]
            members = ["crates/*", "crates/foo/bar"]
        "#}
    );
}

#[test]
fn new_adds_package_to_oddly_formatted_members() {
    let cases = [
        (
            indoc! {r#"
                [workspace]
                members = [
                    "first"
                ,
                    "second"
                ]
            "#},
            indoc! {r#"
                [workspace]
                members = [
                    "first"
                ,
                    "second"
                ,
                    "third"
                ]
            "#},
        ),
        (
            indoc! {r#"
                [workspace]
                members = [ "first" , "second" ]
            "#},
            indoc! {r#"
                [workspace]
                members = [ "first" , "second" , "third" ]
            "#},
        ),
        (
            indoc! {r#"
                [workspace]
                members = [
                  "first", # first comment
                  "second" # second comment
                ]
            "#},
            indoc! {r#"
                [workspace]
                members = [
                  "first", # first comment
                  "second" # second comment
                ,
                  "third"
                ]
            "#},
        ),
        (
            indoc! {r#"
                [workspace]
                members = [
                    "first",
                ]
            "#},
            indoc! {r#"
                [workspace]
                members = [
                    "first",
                    "third",
                ]
            "#},
        ),
        (
            indoc! {r#"
                [workspace]
                members = []
            "#},
            indoc! {r#"
                [workspace]
                members = ["third"]
            "#},
        ),
        (
            indoc! {r#"
                [workspace]
            "#},
            indoc! {r#"
                [workspace]
                members = ["third"]
            "#},
        ),
    ];

    for (before, after) in cases {
        let pt = assert_fs::TempDir::new().unwrap();
        pt.child("Scarb.toml").write_str(before).unwrap();

        Scarb::quick_command()
            .args(["new", "third", "--no-vcs"])
            .env("SCARB_INIT_EMPTY", "true")
            .current_dir(&pt)
            .assert()
            .success();

        assert_eq!(fs::read_to_string(pt.child("Scarb.toml")).unwrap(), after);
    }
}

#[test]
fn new_without_workspace_member() {
    let pt = assert_fs::TempDir::new().unwrap();
    let manifest = indoc! {r#"
        [workspace]
        members = ["first"]
    "#};
    pt.child("Scarb.toml").write_str(manifest).unwrap();

    Scarb::quick_command()
        .args(["new", "second", "--no-vcs", "--no-workspace-member"])
        .env("SCARB_INIT_EMPTY", "true")
        .current_dir(&pt)
        .assert()
        .success()
        .stdout_eq(indoc! {r#"
            Created `second` package.
        "#});

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        manifest
    );
}

#[test]
fn init_without_workspace_member() {
    let pt = assert_fs::TempDir::new().unwrap();
    let manifest = indoc! {r#"
        [workspace]
        members = ["first"]
    "#};
    pt.child("Scarb.toml").write_str(manifest).unwrap();
    let t = pt.child("second");
    t.create_dir_all().unwrap();

    Scarb::quick_command()
        .args(["init", "--no-vcs", "--no-workspace-member"])
        .env("SCARB_INIT_EMPTY", "true")
        .current_dir(&t)
        .assert()
        .success()
        .stdout_eq(indoc! {r#"
            Created package.
        "#});

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        manifest
    );
}

#[cfg(unix)]
#[test]
fn new_does_not_add_workspace_member_when_snforge_fails() {
    use std::os::unix::fs::PermissionsExt;

    let pt = assert_fs::TempDir::new().unwrap();
    let manifest = indoc! {r#"
        [workspace]
        members = ["first"]
    "#};
    pt.child("Scarb.toml").write_str(manifest).unwrap();

    let bin = assert_fs::TempDir::new().unwrap();
    let snforge = bin.child("snforge");
    snforge.write_str("#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(snforge.path(), fs::Permissions::from_mode(0o755)).unwrap();

    Scarb::quick_command()
        .args([
            "new",
            "second",
            "--no-vcs",
            "--test-runner",
            "starknet-foundry",
        ])
        .env("PATH", path_with_temp_dir(&bin))
        .current_dir(&pt)
        .assert()
        .failure()
        .stdout_eq(indoc! {r#"
            error: failed to create package `second` at: second

            Caused by:
                snforge exited with exit status: 1
        "#});

    assert_eq!(
        fs::read_to_string(pt.child("Scarb.toml")).unwrap(),
        manifest
    );
}
