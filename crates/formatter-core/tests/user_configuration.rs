use formatter_config::Config;
use formatter_core::{format, validate};
fn config() -> Config
{
    Config::from_toml("[general]\npreset='systems'\n[backend]\nrustfmt=false\n[alignment]\nfunction_parameters=false\n[functions]\nparameters_layout='Auto'",None)
        .unwrap()
}
#[test]
fn auto_collapses_fitting_parameters_and_removes_old_column_padding()
{
    let source = "fn f(\n    a:          u8,\n    longer:     u64,\n) {}\n";
    let out    = format(source, &config()).unwrap();
    assert!(out.contains("fn f(a: u8, longer: u64,)"), "{out}");
    validate(source, &out, "compact parameters").unwrap();
    assert_eq!(format(&out, &config()).unwrap(), out);
}
#[test]
fn long_parameters_stay_multiline_without_column_padding()
{
    let mut c = config();
    c.general.max_width = 40;
    let source = "fn function_with_a_long_name(\n    a:           ReallyLongTypeName,\n    longer:      AnotherLongTypeName,\n) {}\n";
    let out = format(source, &c).unwrap();
    assert!(out.contains("\n    a: ReallyLongTypeName"), "{out}");
    assert!(out.contains("\n    longer: AnotherLongTypeName"));
    assert_eq!(format(&out, &c).unwrap(), out);
}
#[test]
fn standard_derives_allow_field_alignment_but_custom_derives_stay_opaque()
{
    let source = "#[derive(Debug, Clone, PartialEq, Eq, Hash)]\nstruct S {\n    a: u8,\n    longer: u64,\n}\n";
    let out    = format(source, &config()).unwrap();
    assert!(out.contains("a:      u8"), "{out}");
    validate(source, &out, "derived fields").unwrap();
    assert_eq!(format(&out, &config()).unwrap(), out);
    let custom = source.replace("Debug, Clone, PartialEq, Eq, Hash", "Debug, CustomDerive");
    assert_eq!(format(&custom, &config()).unwrap(), custom);
}
#[test]
fn comments_in_parameters_prevent_compaction_and_self_stays_intact()
{
    let source = "impl S {fn f(\n    &mut self,\n    // keep comment\n    x:     u8,\n    longer: u64,\n) {}}\n";
    let out    = format(source, &config()).unwrap();
    assert!(out.contains("&mut self,"));
    assert!(out.contains("// keep comment"));
    assert!(out.contains("x: u8"));
    validate(source, &out, "comment barrier").unwrap();
}

#[test]
fn builtin_inner_attributes_allow_formatting_and_remain_byte_exact()
{
    for attribute in [
        "#![allow(dead_code)]",
        "#![ forbid ( unsafe_code ) ]",
        "#![no_std]",
        "#![no_main]",
        "#![recursion_limit = \"256\"]",
        "#![doc = \"keep   these spaces\"]",
    ]
    {
        for newline in ["\n", "\r\n"]
        {
            let source = format!("{attribute}{newline}fn f(){{let x=1;}}{newline}");
            let out    = format(&source, &config()).unwrap();
            assert_ne!(out, source, "{attribute}");
            assert!(out.starts_with(attribute), "{out}");
            assert!(!out.contains("fn f(){"), "{out}");
            validate(&source, &out, "inner attribute").unwrap();
            assert_eq!(format(&out, &config()).unwrap(), out);
        }
    }
}

#[test]
fn inner_attributes_respect_module_scope_and_custom_protections()
{
    let source = "mod m {\n#![allow(dead_code)]\nfn f(){let x=1;}\n}\nfn g(){let y=2;}\n";
    let out    = format(source, &config()).unwrap();
    assert!(!out.contains("fn f(){"), "{out}");
    assert!(!out.contains("fn g(){"), "{out}");
    validate(source, &out, "module inner attribute").unwrap();
    assert_eq!(format(&out, &config()).unwrap(), out);

    for attribute in [
        "#![rustfmt::skip]",
        "#![custom]",
        "#![doc_custom]",
        "#![doc::custom]",
    ]
    {
        let body = format!("{attribute}\nfn f(){{let x=1;}}\n");
        assert_eq!(format(&body, &config()).unwrap(), body);
        let source = format!("mod m {{\n{body}}}\nfn g(){{let y=2;}}\n");
        let out    = format(&source, &config()).unwrap();
        assert!(out.contains(&body), "{out}");
        assert!(!out.contains("fn g(){"), "{out}");
        assert_eq!(format(&out, &config()).unwrap(), out);
    }
}
