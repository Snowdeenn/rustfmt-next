use formatter_config::Config;
use formatter_core::{format, validate};
fn config(style: &str) -> Config
{
    Config::from_toml(
        &format!("[backend]\nrustfmt=false\n[braces]\ndefault='{style}'"),
        None,
    )
        .unwrap()
}
fn check(source: &str, expected: &str, c: &Config)
{
    let out = format(source, c).unwrap();
    assert_eq!(out, expected);
    validate(source, &out, "brace test").unwrap();
    assert_eq!(format(&out, c).unwrap(), out);
}
#[test]
fn allman_and_kr_expand_nested_blocks()
{
    let input = "fn f(){if ready(){work();}else{wait();}}\n";
    check(
        input,
        "fn f()\n{\n    if ready()\n    {\n        work();\n    }\n    else\n    {\n        wait();\n    }\n}\n",
        &config("Allman"),
    );
    check(
        input,
        "fn f() {\n    if ready() {\n        work();\n    } else {\n        wait();\n    }\n}\n",
        &config("KR"),
    );
}
#[test]
fn per_construct_and_stroustrup()
{
    let c = Config::from_toml(
        "[backend]\nrustfmt=false\n[braces]\ndefault='Preserve'\nfunctions='Allman'",
        None,
    )
        .unwrap();
    check(
        "fn f(){if a { b(); }}\n",
        "fn f()\n{\n    if a { b(); }\n}\n",
        &c,
    );
    let input = "fn f(){if a {b();}else{c();}}\n";
    let out   = format(input, &config("Stroustrup")).unwrap();
    assert!(out.contains("if a {\n"));
    assert!(out.contains("}\n    else {"));
    check(input, &out, &config("Stroustrup"));
}
#[test]
fn every_rust_brace_context_and_protections()
{
    let source = "#[repr(C)]\nstruct S { x:u32, y:u64 }\nunion U { x:u32, y:u64 }\nenum E { A, B { x:u8 } }\ntrait T { fn f() {} }\nimpl S { fn f(){for x in xs {go();}while ready(){go();}loop{break;}} }\nmod m { fn f(){} }\nunsafe extern \"C\" { fn ffi(); }\nfn f(){let s=S{x:1,y:2};let c=||{go();};let a=async move{go();};let c=const{1};unsafe{go();}match x {0=>{go();},_=>{go();},};{go();}}\nmacro_rules! untouched { () => {  a   b  }; }\n";
    let out = format(source, &config("Allman")).unwrap();
    for fragment in [
        "struct S\n{",
        "union U\n{",
        "trait T\n{",
        "impl S\n{",
        "mod m\n{",
        "unsafe extern \"C\"\n{",
        "unsafe\n    {",
        "async move\n    {",
        "const\n    {",
    ]
    {
        assert!(out.contains(fragment), "missing {fragment}\n{out}");
    }
    assert!(out.contains("macro_rules! untouched { () => {  a   b  }; }"));
    check(source, &out, &config("Allman"));
}
#[test]
fn empty_blocks_comments_crlf_and_preserve()
{
    check("fn f(){}\r\n", "fn f()\r\n{\r\n}\r\n", &config("Allman"));
    check("fn f()\n{}\n", "fn f() {}\n", &config("KR"));
    let s   = "fn f() // header\n{ /* table  | */\n    let x = r#\"raw\n  string\"#;\n}\n";
    let out = format(s, &config("KR")).unwrap();
    validate(s, &out, "test").unwrap();
    assert!(out.contains("// header\n{"));
    check(s, s, &config("Preserve"));
}
#[test]
fn skip_custom_attributes_and_off_on_freeze_exact_regions()
{
    let source = "#[rustfmt::skip]\nfn skipped(){ a(  ); }\n#[custom]\nfn custom(){ b(  ); }\n// rustfmt-next: off\nfn off(){ c(  ); }\n// rustfmt-next: on\nfn changed(){ call(); }\n";
    let out = format(source, &config("Allman")).unwrap();
    for original in [
        "fn skipped(){ a(  ); }",
        "fn custom(){ b(  ); }",
        "fn off(){ c(  ); }",
    ]
    {
        assert!(out.contains(original));
    }
    assert!(out.contains("fn changed()\n{\n    call();\n}"));
    check(source, &out, &config("Allman"));
}
#[test]
fn unsupported_brace_indentation_is_explicit()
{
    for style in ["GNU", "Whitesmiths"]
    {
        assert!(Config::from_toml(&format!("[braces]\ndefault='{style}'"), None).is_err());
    }
}

#[test]
fn nested_and_unclosed_directives_stay_protected()
{
    let source = "// rustfmt-next: off\nfn a(){x(  );}\n// rustfmt-next: off\nfn b(){y(  );}\n// rustfmt-next: on\nfn c(){z(  );}\n// rustfmt-next: on\nfn d(){}\n";
    let out = format(source, &config("Allman")).unwrap();
    assert!(out.contains("fn c(){z(  );}"));
    assert!(out.contains("fn d()\n{"));
    let off = "// rustfmt-next: off\nfn f(){call(  );}\n";
    check(off, off, &config("Allman"));
}
