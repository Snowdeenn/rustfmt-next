use formatter_config::Config;
use formatter_core::format;
#[test]
#[ignore = "requires rustfmt on the installed nightly toolchain"]
fn nightly_backend() {
    let mut config = Config::preset("systems").unwrap();
    config.backend.toolchain = "nightly".into();
    let source = "fn f(){let x=0xdeadbeefu32;}\n";
    let out = format(source, &config).unwrap();
    assert!(out.contains("0xDEAD_BEEFu32"));
    assert_eq!(format(&out, &config).unwrap(), out);
}
#[test]
fn advanced_fixture_compiles_before_and_after()
{
    let source = "struct S{x:u32,width:u64}\nimpl S{fn size(&self)->u64{let row=self.x as u64;let longer=self.width;if row>0 && longer>0 {row+longer}else{0}}}\nconst MASK:u64=0xdeadbeef;\n";
    let mut config = Config::preset("systems").unwrap();
    config.backend.rustfmt = false;
    let formatted = format(source, &config).unwrap();
    let dir       = tempfile::tempdir().unwrap();
    for (name, code) in [("before", source), ("after", formatted.as_str())]
    {
        let path = dir.path().join(format!("{name}.rs"));
        std::fs::write(&path, code).unwrap();
        let output = std::process::Command::new("rustc")
            .args([
                "--edition=2024",
                "--crate-type=lib",
                "--emit=metadata",
                "--out-dir",
            ])
            .arg(dir.path())
            .arg(path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
