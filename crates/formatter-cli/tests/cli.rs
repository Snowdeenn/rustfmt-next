use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
fn cli(dir: &Path, args: &[&str]) -> Output
{
    Command::new(env!("CARGO_BIN_EXE_rustfmt-next"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}
fn stdin(dir: &Path, source: &str, extra: &[&str]) -> Output
{
    let mut child = Command::new(env!("CARGO_BIN_EXE_rustfmt-next"))
        .current_dir(dir)
        .arg("--stdin")
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
fn success(output: &Output)
{
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn check_diff_write_and_idempotence()
{
    let dir      = tempfile::tempdir().unwrap();
    let file     = dir.path().join("test.rs");
    let input    = include_str!("fixtures/basic.input.rs");
    let expected = include_str!("fixtures/basic.expected.rs");
    fs::write(&file, input).unwrap();
    let check = cli(dir.path(), &["--check", "test.rs"]);
    assert_eq!(
        check.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let diff = cli(dir.path(), &["--diff", "test.rs"]);
    assert_eq!(diff.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&diff.stdout).contains("@@"));
    assert_eq!(fs::read_to_string(&file).unwrap(), input);
    let stdout = cli(dir.path(), &["--stdout", "test.rs"]);
    success(&stdout);
    assert_eq!(String::from_utf8(stdout.stdout).unwrap(), expected);
    assert_eq!(fs::read_to_string(&file).unwrap(), input);
    success(&cli(dir.path(), &["test.rs"]));
    assert_eq!(fs::read_to_string(&file).unwrap(), expected);
    success(&cli(dir.path(), &["--check", "test.rs"]));
}
#[test]
fn stdin_is_clean_and_errors_have_codes()
{
    let dir    = tempfile::tempdir().unwrap();
    let result = stdin(dir.path(), "fn f( ){let x=1;}\n", &[]);
    success(&result);
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "fn f() {\n    let x = 1;\n}\n"
    );
    assert!(result.stderr.is_empty());
    let result = stdin(dir.path(), "fn broken(", &[]);
    assert_eq!(result.status.code(), Some(3));
    assert!(result.stdout.is_empty());
    assert_eq!(
        cli(dir.path(), &["--preset", "unknown", "--print-config"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(cli(dir.path(), &["missing.rs"]).status.code(), Some(5));
}

#[test]
fn check_detects_changes_under_builtin_inner_attributes()
{
    let dir    = tempfile::tempdir().unwrap();
    let source = "#![allow(dead_code)]\nfn f(){let x=1;}\n";
    fs::write(dir.path().join("test.rs"), source).unwrap();
    // Cover native formatting and the default backend configuration: attributes
    // bypass Rustfmt, so both must still run the native passes.
    for backend in [false, true]
    {
        fs::write(
            dir.path().join("rustfmt-next.toml"),
            format!("[general]\npreset='systems'\n[backend]\nrustfmt={backend}\n"),
        )
            .unwrap();
        fs::write(dir.path().join("test.rs"), source).unwrap();
        let check = cli(dir.path(), &["--check", "test.rs"]);
        assert_eq!(check.status.code(), Some(1), "{check:?}");
        assert_eq!(
            fs::read_to_string(dir.path().join("test.rs")).unwrap(),
            source
        );
        success(&cli(dir.path(), &["test.rs"]));
        let out = fs::read_to_string(dir.path().join("test.rs")).unwrap();
        assert!(out.starts_with("#![allow(dead_code)]\n"), "{out}");
        assert!(!out.contains("fn f(){"), "{out}");
        success(&cli(dir.path(), &["--check", "test.rs"]));
        let piped = stdin(dir.path(), source, &[]);
        success(&piped);
        assert_eq!(piped.stdout, out.as_bytes());
        let second = stdin(dir.path(), &out, &[]);
        success(&second);
        assert_eq!(second.stdout, out.as_bytes());
    }
}
#[test]
fn configuration_discovery_overrides_and_init()
{
    let dir = tempfile::tempdir().unwrap();
    success(&cli(dir.path(), &["--init", "--preset", "preserve"]));
    assert_eq!(cli(dir.path(), &["--init"]).status.code(), Some(5));
    fs::create_dir(dir.path().join("src")).unwrap();
    let input = "fn f( ){ }\r\n";
    fs::write(dir.path().join("src/test.rs"), input).unwrap();
    success(&cli(dir.path(), &["src/"]));
    assert_eq!(
        fs::read_to_string(dir.path().join("src/test.rs")).unwrap(),
        input
    );
    let result = cli(
        dir.path(),
        &[
            "--print-config",
            "--max-width",
            "80",
            "--backend-rustfmt",
            "true",
        ],
    );
    success(&result);
    assert!(String::from_utf8_lossy(&result.stdout).contains("max_width = 80"));
    fs::write(
        dir.path().join("src/rustfmt-next.toml"),
        "[general]\nunknown=true",
    )
        .unwrap();
    assert_eq!(cli(dir.path(), &["src/"]).status.code(), Some(2));
}
#[test]
fn preservation_and_crlf()
{
    let dir = tempfile::tempdir().unwrap();
    for input in [
        "fn f(){m!( a   b );}\r\n",
        "#[rustfmt::skip]\nfn f( ){ }\n",
        "// rustfmt-next: off\nfn f( ){ }\n// rustfmt-next: on\n",
        "macro_rules! x { () => {  }; }\n",
    ]
    {
        let output = stdin(dir.path(), input, &[]);
        success(&output);
        assert_eq!(output.stdout, input.as_bytes());
    }
    let output = stdin(dir.path(), "fn f( ){ }\r\n", &[]);
    success(&output);
    assert_eq!(output.stdout, b"fn f() {}\r\n");
    let input  = "fn f(){let s=r#\" raw  text \"#;let b=b\"bytes\";let c='é'; /* table |  a */}\n";
    let output = stdin(dir.path(), input, &[]);
    success(&output);
    let output2 = stdin(
        dir.path(),
        std::str::from_utf8(&output.stdout).unwrap(),
        &[],
    );
    success(&output2);
    assert_eq!(output.stdout, output2.stdout);
}
#[test]
fn invalid_batch_never_writes_earlier_files()
{
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.rs"), "fn f( ){ }").unwrap();
    fs::write(dir.path().join("z.rs"), "fn broken(").unwrap();
    assert_eq!(cli(dir.path(), &["."]).status.code(), Some(3));
    assert_eq!(
        fs::read_to_string(dir.path().join("a.rs")).unwrap(),
        "fn f( ){ }"
    );
}
#[test]
fn excludes_build_output_and_gitignore()
{
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(".git")).unwrap();
    fs::create_dir(dir.path().join("target")).unwrap();
    fs::write(dir.path().join(".gitignore"), "ignored.rs\n").unwrap();
    for file in ["ignored.rs", "target/broken.rs", ".git/broken.rs"]
    {
        fs::write(dir.path().join(file), "invalid Rust here").unwrap();
    }
    fs::write(dir.path().join("ok.rs"), "fn f() {}\n").unwrap();
    success(&cli(dir.path(), &["--check"]));
}
#[test]
fn cargo_subcommand_and_workspace_all()
{
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname='fixture'\nversion='0.1.0'\nedition='2024'\n",
    )
        .unwrap();
    fs::write(dir.path().join("src/lib.rs"), "fn f() {}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cargo-fmt-next"))
        .current_dir(dir.path().join("src"))
        .args(["fmt-next", "--all", "--check"])
        .output()
        .unwrap();
    success(&output);
}
#[test]
fn validation_failure_preserves_file()
{
    let dir = tempfile::tempdir().unwrap();
    // Backend fallback must not suppress a validation failure.
    fs::write(
        dir.path().join("rustfmt-next.toml"),
        "[backend]\nfallback='Preserve'\n",
    )
        .unwrap();
    // Rustfmt inserts a trailing comma. Phase 1 deliberately rejects token changes.
    let source = "fn f(){match 0 { 0 => (), _ => () }}\n";
    fs::write(dir.path().join("test.rs"), source).unwrap();
    let output = cli(dir.path(), &["test.rs"]);
    assert_eq!(
        output.status.code(),
        Some(4),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("test.rs")).unwrap(),
        source
    );
}
#[cfg(unix)]
#[test]
fn symlink_refused_and_mode_preserved()
{
    use std::os::unix::fs::{PermissionsExt, symlink};
    let dir  = tempfile::tempdir().unwrap();
    let file = dir.path().join("test.rs");
    fs::write(&file, "fn f( ){ }").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    success(&cli(dir.path(), &["test.rs"]));
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o640
    );
    symlink(&file, dir.path().join("link.rs")).unwrap();
    assert_eq!(cli(dir.path(), &["link.rs"]).status.code(), Some(5));
}

#[test]
fn backend_missing_fallback_and_preserve_without_rustfmt()
{
    let dir    = tempfile::tempdir().unwrap();
    let file   = dir.path().join("test.rs");
    let source = "fn f( ){ }\n";
    fs::write(&file, source).unwrap();
    let invoke = |args: &[&str]|
    {
        Command::new(env!("CARGO_BIN_EXE_rustfmt-next"))
            .current_dir(dir.path())
            .env("PATH", dir.path())
            .args(args)
            .output()
            .unwrap()
    };
    assert_eq!(invoke(&["--stdout", "test.rs"]).status.code(), Some(5));
    let result = invoke(&["--stdout", "test.rs", "--preset", "preserve"]);
    success(&result);
    assert_eq!(result.stdout, source.as_bytes());
    fs::write(
        dir.path().join("rustfmt-next.toml"),
        "[backend]\nfallback='Preserve'\n",
    )
        .unwrap();
    let result = invoke(&["--stdout", "test.rs"]);
    success(&result);
    assert_eq!(result.stdout, source.as_bytes());
}

#[test]
fn large_input_cannot_deadlock_backend_pipes()
{
    let dir    = tempfile::tempdir().unwrap();
    let source = format!("fn f() {{\n{}\n}}\n", "let value=1;\n".repeat(10_000));
    let result = stdin(dir.path(), &source, &[]);
    success(&result);
    assert!(result.stdout.len() > source.len());
}

#[test]
fn cli_overrides_precede_validation_even_in_empty_directories()
{
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        cli(dir.path(), &["--max-width", "0"]).status.code(),
        Some(2)
    );
    fs::write(
        dir.path().join("rustfmt-next.toml"),
        "[general]\nmax_width=0\n",
    )
        .unwrap();
    success(&cli(dir.path(), &["--print-config", "--max-width", "80"]));
}

#[test]
fn alignment_cli_config_backend_and_independent_mode()
{
    let dir         = tempfile::tempdir().unwrap();
    let config_file = dir.path().join("rustfmt-next.toml");
    let settings    = "[alignment]\nenabled=true\n";
    fs::write(&config_file, settings).unwrap();
    let input    = include_str!("fixtures/declarations.input.rs");
    let expected = include_str!("fixtures/declarations.expected.rs");
    let output   = stdin(dir.path(), input, &[]);
    success(&output);
    assert_eq!(output.stdout, expected.as_bytes());
    let second = stdin(dir.path(), expected, &[]);
    success(&second);
    assert_eq!(second.stdout, expected.as_bytes());
    fs::write(
        &config_file,
        format!("[backend]\nrustfmt=false\n{settings}"),
    )
        .unwrap();
    let output = stdin(dir.path(), input, &[]);
    success(&output);
    assert_eq!(output.stdout, expected.as_bytes());
    fs::write(dir.path().join("test.rs"), input).unwrap();
    assert_eq!(
        cli(dir.path(), &["--check", "test.rs"]).status.code(),
        Some(1)
    );
    let diff = cli(dir.path(), &["--diff", "test.rs"]);
    assert_eq!(diff.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&diff.stdout).contains("+const A:    u8  = 1;"));
    success(&cli(dir.path(), &["test.rs"]));
    assert_eq!(
        fs::read_to_string(dir.path().join("test.rs")).unwrap(),
        expected
    );
    success(&cli(dir.path(), &["--check", "test.rs"]));
}

#[test]
fn phase2_backend_and_all_file_output_modes()
{
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("rustfmt-next.toml"),
        "[alignment]\nenabled=true\n",
    )
        .unwrap();
    let input    = include_str!("fixtures/phase2.backend.input.rs");
    let expected = include_str!("fixtures/phase2.backend.expected.rs");
    let output   = stdin(dir.path(), input, &[]);
    success(&output);
    assert_eq!(output.stdout, expected.as_bytes());
    let second = stdin(dir.path(), expected, &[]);
    success(&second);
    assert_eq!(second.stdout, expected.as_bytes());
    fs::write(dir.path().join("test.rs"), input).unwrap();
    assert_eq!(
        cli(dir.path(), &["--check", "test.rs"]).status.code(),
        Some(1)
    );
    assert_eq!(
        cli(dir.path(), &["--diff", "test.rs"]).status.code(),
        Some(1)
    );
    let stdout = cli(dir.path(), &["--stdout", "test.rs"]);
    success(&stdout);
    assert_eq!(stdout.stdout, expected.as_bytes());
    assert_eq!(
        fs::read_to_string(dir.path().join("test.rs")).unwrap(),
        input
    );
    success(&cli(dir.path(), &["test.rs"]));
    assert_eq!(
        fs::read_to_string(dir.path().join("test.rs")).unwrap(),
        expected
    );
    success(&cli(dir.path(), &["--check", "test.rs"]));
    let printed = cli(dir.path(), &["--print-config"]);
    success(&printed);
    let resolved = String::from_utf8(printed.stdout).unwrap();
    let parsed   = formatter_config::Config::from_toml(&resolved, None).unwrap();
    assert!(
        parsed.alignment.function_parameters
            && parsed.alignment.struct_fields
            && parsed.alignment.match_arms
    );
}

#[test]
fn known_closure_grammar_limitation_never_writes_input()
{
    let dir   = tempfile::tempdir().unwrap();
    let input = "fn f() { let closure = |a: u32, longer: u32,| a; }\n";
    fs::write(dir.path().join("test.rs"), input).unwrap();
    let output = cli(dir.path(), &["test.rs"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported syntax"));
    assert_eq!(
        fs::read_to_string(dir.path().join("test.rs")).unwrap(),
        input
    );
}

#[test]
fn parallel_diffs_and_errors_are_deterministic_and_never_partially_write()
{
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("rustfmt-next.toml"),
        "[backend]\nrustfmt=false\n[braces]\ndefault='Allman'\n",
    )
        .unwrap();
    for name in ["a.rs", "b.rs", "c.rs", "d.rs"]
    {
        fs::write(dir.path().join(name), "fn f(){go();}\n").unwrap();
    }
    let serial   = cli(dir.path(), &["--diff", "--threads", "1"]);
    let parallel = cli(dir.path(), &["--diff", "--threads", "4"]);
    assert_eq!(serial.status.code(), Some(1));
    assert_eq!(parallel.status.code(), Some(1));
    assert_eq!(serial.stdout, parallel.stdout);
    fs::write(dir.path().join("z.rs"), "fn broken(").unwrap();
    assert_eq!(cli(dir.path(), &["--threads", "4"]).status.code(), Some(3));
    assert_eq!(
        fs::read_to_string(dir.path().join("a.rs")).unwrap(),
        "fn f(){go();}\n"
    );
    assert_eq!(
        cli(dir.path(), &["--threads", "257"]).status.code(),
        Some(2)
    );
}
#[test]
fn editor_virtual_path_and_edition_use_nested_configuration()
{
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("nested")).unwrap();
    fs::write(
        dir.path().join("nested/rustfmt-next.toml"),
        "[backend]\nrustfmt=false\n[braces]\ndefault='Allman'\n",
    )
        .unwrap();
    let out = stdin(
        dir.path(),
        "fn f(){}\n",
        &["--stdin-filepath", "nested/virtual.rs", "--edition", "2024"],
    );
    success(&out);
    assert_eq!(out.stdout, b"fn f()\n{\n}\n");
    assert_eq!(
        stdin(dir.path(), "fn f(){}", &["--edition", "2021"])
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn formatter_specific_ignore_file_protects_golden_inputs()
{
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".rustfmt-nextignore"), "golden.rs\n").unwrap();
    fs::write(dir.path().join("golden.rs"), "invalid Rust").unwrap();
    fs::write(dir.path().join("ok.rs"), "fn f() {}\n").unwrap();
    success(&cli(dir.path(), &["--check"]));
    assert_eq!(
        cli(dir.path(), &["--check", "golden.rs"]).status.code(),
        Some(3)
    );
}

#[test]
fn prism_multiline_import_backend_comma_normalization_is_stable()
{
    // Import reproduced from Prism's crates/prism-v1/src/lib.rs.
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("rustfmt-next.toml"),
        "[general]\nmax_width=120\n",
    )
        .unwrap();
    let source = include_str!("fixtures/prism-import.input.rs");
    let first  = stdin(dir.path(), source, &[]);
    success(&first);
    let formatted = String::from_utf8(first.stdout).unwrap();
    assert_eq!(
        formatted,
        "pub use draw::{batch::DrawCommandBuffer, colors::Color, commands::DrawCommand, text::TextRenderer};\n"
    );
    let second = stdin(dir.path(), &formatted, &[]);
    success(&second);
    assert_eq!(second.stdout, formatted.as_bytes());
}
