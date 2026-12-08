use formatter_config::Config;
use formatter_core::{format, validate};

#[test]
fn deeply_nested_lists_and_closures_use_structural_indentation()
{
    let config=Config::from_toml("[backend]\nrustfmt=false\n[braces]\ndefault='Allman'\n[functions]\nparameters_layout='Tall'\narguments_layout='Tall'\n[expressions]\nchain_layout='Vertical'",None)
        .unwrap();
    let source = "fn f(){outer(inner(deeper(last(values.iter().any(|cmd| predicate(cmd))))));}\n";
    let out    = format(source, &config).unwrap();
    assert_eq!(format(&out, &config).unwrap(), out);
    validate(source, &out, "nested-list regression").unwrap();
    assert!(out.contains("predicate(\n"));
}
#[test]
fn crlf_comment_terminators_are_not_comment_payload()
{
    let source =
        "fn f(){ // inline note\n    call(); // trailing note\n    // standalone note\n}\n";
    let config=Config::from_toml("[general]\nnewline_style='Windows'\nhard_tabs=true\n[backend]\nrustfmt=false\n[braces]\ndefault='Allman'",None)
        .unwrap();
    let out = format(source, &config).unwrap();
    assert!(out.contains("// standalone note\r\n"));
    validate(source, &out, "CRLF regression").unwrap();
    assert_eq!(format(&out, &config).unwrap(), out);
    assert!(validate("// payload\r", "// payload", "EOF CR payload").is_err());
    assert!(validate("/* payload\r */", "/* payload */", "block payload").is_err());
}
