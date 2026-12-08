use formatter_config::Config;
use formatter_core::{format, validate};
fn config(text: &str) -> Config
{
    Config::from_toml(&format!("[backend]\nrustfmt=false\n{text}"), None).unwrap()
}
fn fixed(s: &str, c: &Config) -> String
{
    let out = format(s, c).unwrap();
    assert_eq!(format(&out, c).unwrap(), out);
    out
}
#[test]
fn numeric_radices_grouping_case_and_suffixes()
{
    let c = config(
        "[numeric]\nhex_literal_case='Upper'\nhex_grouping=true\nbinary_grouping=true\ndecimal_grouping=true",
    );
    let source = "const A:u64=0xdeadbeef_u64;\nconst B:u16=0b10101010;\nconst C:u64=8589934592;\nconst D:u8=0o123;\n";
    let out    = fixed(source, &c);
    assert!(out.contains("0xDEAD_BEEFu64"));
    assert!(out.contains("0b1010_1010"));
    assert!(out.contains("8_589_934_592"));
    assert!(out.contains("0o123"));
    assert!(validate(source, &out, "strict").is_err());
    let source = "fn f(){let x=0x0000_abcdusize;macro_literal!(0xabcdef);let s=\"0xabcdef\";}";
    let out    = fixed(source, &c);
    assert!(out.contains("0x0000_ABCDusize"));
    assert!(out.contains("macro_literal!(0xabcdef)"));
    assert!(out.contains("\"0xabcdef\""));
}
#[test]
fn numeric_options_are_validated()
{
    for text in [
        "[numeric]\nhex_group_size=0",
        "[numeric]\npreserve_suffixes=false",
        "[safety]\nvalidate_tokens=false",
    ]
    {
        assert!(Config::from_toml(text, None).is_err());
    }
}
#[test]
fn leading_and_trailing_operators_preserve_precedence()
{
    let source = "fn f(){\n    let x = alpha +\n        beta * gamma - delta;\n}\n";
    for position in ["Leading", "Trailing"]
    {
        let c = config(&format!(
            "[expressions]\nbinary_operator_position='{position}'\nbinary_operator_indent='Fixed'"
        ));
        let out = fixed(source, &c);
        validate(source, &out, "operators").unwrap();
        if position == "Leading"
        {
            assert!(out.contains("\n        + beta"));
            assert!(out.contains("\n        * gamma"));
        }
        else
        {
            assert!(out.contains("alpha +\n"));
            assert!(out.contains("beta *\n"));
        }
    }
}
#[test]
fn vertical_conditions_spacing_and_comment_barriers()
{
    let c      = config("[expressions]\ncondition_layout='Vertical'\nif_spacing=2");
    let source = "fn f(){\n    if ready && count > 1 {go();}\n}\n";
    let out    = fixed(source, &c);
    assert!(out.contains("if  ready\n        && count > 1"));
    validate(source, &out, "condition").unwrap();
    let source = "fn f(){\n    let x = a // keep  exactly\n        + b;\n}\n";
    let out = fixed(
        source,
        &config("[expressions]\nbinary_operator_position='Leading'"),
    );
    assert!(out.contains("// keep  exactly"));
    validate(source, &out, "comments").unwrap();
}
#[test]
fn operands_align_inside_parentheses_without_reordering()
{
    let c = config("[alignment]\nenabled=true\nbinary_operands=true");
    let source =
        "fn f(){\n    let x = (a << A)\n          | (longer << B)\n          | (b << C);\n}\n";
    let out = fixed(source, &c);
    assert!(out.contains("(a      << A)"));
    assert!(out.contains("(b      << C)"));
    validate(source, &out, "operands").unwrap();
}
#[test]
fn chains_and_lists_wrap_without_adding_commas()
{
    let c = config(
        "[functions]\nparameters_layout='Tall'\narguments_layout='Tall'\n[expressions]\nchain_layout='Vertical'",
    );
    let source = "fn f(a:u8,b:u64){\n    service.first(a).second(b).await;\n}\n";
    let out    = fixed(source, &c);
    assert!(out.contains("fn f(\n    a:u8,\n    b:u64\n)"));
    assert!(out.contains("\n        .first("));
    assert!(out.contains("\n        .second("));
    assert!(out.contains("\n        .await"));
    validate(source, &out, "chain and lists").unwrap();
}
#[test]
fn comment_groups_preserve_content_and_width()
{
    let c      = config("[comments]\nalign_trailing=true");
    let source = "const A:u8=1; //  A\nconst LONG:u64=2; // B\n\nconst X:u8=0; // singleton\n";
    let out    = fixed(source, &c);
    assert!(out.contains("A:u8=1;     //  A"));
    assert!(out.contains("X:u8=0; // singleton"));
    validate(source, &out, "trailing comments").unwrap();
}
#[test]
fn presets_and_combined_pipeline_reach_a_fixed_point()
{
    let source = "#[repr(C)]\nstruct S { x:u32, width:u64 }\nimpl S {fn f(){let x=0xdeadbeef;let longer=0x10000;if ready && count>1 {run();}else{wait();}}}\n";
    for preset in ["default", "systems", "gpuopen", "compact", "preserve"]
    {
        let c   = Config::preset(preset).unwrap();
        let out = fixed(source, &c);
        assert!(out.contains("#[repr(C)]"));
        if preset     == "systems"
            || preset == "gpuopen"
        {
            assert!(out.contains("struct S\n{"));
            assert!(out.contains("0xDEAD_BEEF"));
        }
    }
}

#[test]
fn explicit_newlines_and_hard_tabs_protect_literal_contents()
{
    let c      = config("[general]\nhard_tabs=true\nnewline_style='Windows'");
    let source = "fn f(){\n    let x = r#\"raw\n  string\"#;\n}\n";
    let out    = fixed(source, &c);
    assert!(out.contains("\r\n\tlet"));
    assert!(out.contains("r#\"raw\n  string\"#"));
    validate(source, &out, "whitespace").unwrap();
}
