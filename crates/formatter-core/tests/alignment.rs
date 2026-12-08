use formatter_config::Config;
use formatter_core::{format, validate};

fn config(extra: &str) -> Config
{
    Config::from_toml(
        &format!("[backend]\nrustfmt=false\n[alignment]\nenabled=true\n{extra}"),
        None,
    )
        .unwrap()
}
fn check(source: &str, expected: &str, config: &Config)
{
    let output = format(source, config).unwrap();
    assert_eq!(output, expected);
    validate(source, &output, "test").unwrap();
    assert_eq!(format(&output, config).unwrap(), output);
}
#[test]
fn golden_declarations()
{
    check(
        include_str!("fixtures/declarations.input.rs"),
        include_str!("fixtures/declarations.expected.rs"),
        &config(""),
    );
}
#[test]
fn comments_blank_lines_and_other_statements_break_groups()
{
    let input = "fn f() {\n    let a = 1;\n    let long = 2;\n\n    let x = 3;\n    // table |  a\n    let enormous = 4;\n    f();\n    let z = 5;\n}\n";
    let expected = input.replacen("let a =", "let a    =", 1);
    check(input, &expected, &config(""));
}
#[test]
fn inline_and_trailing_comments_are_preserved()
{
    let input = "fn f() {\n    let a /* keep */ = 1;\n    let longer = 2;\n    let b = 3; // keep  exactly\n    let longest = 4;\n}\n";
    let expected = input.replace("let b =", "let b      =");
    check(input, &expected, &config(""));
}
#[test]
fn nested_scopes_never_share_groups()
{
    let input = "fn f() {\n    let outside = 0;\n    {\n        let a = 1;\n        let long = 2;\n    }\n    let x = 0;\n}\nfn g() {\n    let far_longer_name = 0;\n}\n";
    check(input, &input.replace("let a =", "let a    ="), &config(""));
}
#[test]
fn constants_in_all_scopes_and_visibility()
{
    let input = "const A: u8 = 1;\npub const B: u64 = 2;\nfn f() {\n    const C: u8 = 3;\n    const LONG: u32 = 4;\n}\nimpl<T> Example<T> {\n    const D: u8 = 5;\n    const NAME: u16 = 6;\n}\ntrait Trait {\n    const DECL: u8;\n    const E: u8 = 7;\n    const LAST: u64 = 8;\n}\n";
    let expected = "const A:     u8  = 1;\npub const B: u64 = 2;\nfn f() {\n    const C:    u8  = 3;\n    const LONG: u32 = 4;\n}\nimpl<T> Example<T> {\n    const D:    u8  = 5;\n    const NAME: u16 = 6;\n}\ntrait Trait {\n    const DECL: u8;\n    const E:    u8  = 7;\n    const LAST: u64 = 8;\n}\n";
    check(input, expected, &config(""));
}
#[test]
fn mixed_types_are_separate_or_together()
{
    let input = "fn f() {\n    let a = 1;\n    let longer: u64 = 2;\n    let z = 3;\n}\n";
    check(input, input, &config(""));
    check(
        input,
        &input
            .replace("let a =", "let a           =")
            .replace("let z =", "let z           ="),
        &config("mixed_local_types='Together'"),
    );
}
#[test]
fn type_alignment_can_be_disabled()
{
    let input = "fn f() {\n    let a: u8 = 1;\n    let long: u64 = 2;\n}\n";
    check(
        input,
        "fn f() {\n    let a: u8     = 1;\n    let long: u64 = 2;\n}\n",
        &config("local_variable_types=false"),
    );
}
#[test]
fn category_switches_and_opt_outs()
{
    let input = "fn f() {\n    let a = 1;\n    const X: u8 = 2;\n    let longest = 3;\n    const HUGE: u64 = 4;\n}\n";
    check(input, input, &config(""));
    let source      = include_str!("fixtures/declarations.input.rs");
    let locals_only = format(source, &config("constants=false")).unwrap();
    assert!(locals_only.starts_with("const A: u8 = 1;\nconst LONG: u64 = 2;"));
    assert!(locals_only.contains("let width     ="));
    let constants_only = format(source, &config("local_variables=false")).unwrap();
    assert!(constants_only.contains("const A:    u8  ="));
    assert!(constants_only.contains("let width ="));
    let mut disabled = config("");
    disabled.alignment.enabled = false;
    check(source, source, &disabled);
}
#[test]
fn width_padding_and_group_size_limits_are_atomic()
{
    let input = "fn f() {\n    let a = 123456789;\n    let very_long_name = 0;\n}\n";
    check(input, input, &config("[alignment.groups]\nmax_padding=2"));
    check(
        input,
        input,
        &config("[alignment.groups]\nminimum_group_size=3"),
    );
    let mut narrow = config("");
    narrow.general.max_width = 30;
    check(input, input, &narrow);
    narrow.alignment.groups.respect_max_width = false;
    check(
        input,
        &input.replace("let a =", "let a              ="),
        &narrow,
    );
}
#[test]
fn optional_blank_line_boundary()
{
    let input = "fn f() {\n    let a = 1;\n\n    let longer = 2;\n}\n";
    check(input, input, &config(""));
    check(
        input,
        &input.replace("let a =", "let a      ="),
        &config("[alignment.groups]\nbreak_on_blank_line=false"),
    );
}
#[test]
fn multiline_initializers_are_opt_in_and_keep_their_contents()
{
    let input = "const A: u64 = {\n    1\n};\nconst LONG: u64 = 2;\nfn f() {\n    let a = {\n        let x = 1;\n        let longer = 2;\n        x\n    };\n    let longest = 3;\n}\n";
    let nested = input.replace("let x =", "let x      =");
    check(input, &nested, &config(""));
    let expected = nested
        .replace("const A: u64", "const A:    u64")
        .replace("let a =", "let a       =");
    check(
        input,
        &expected,
        &config("[alignment.groups]\nbreak_on_multiline=false"),
    );
}
#[test]
fn unicode_tabs_and_crlf_use_display_columns()
{
    let input = "fn f() {\r\n\tlet 漢 = 1;\r\n\tlet long = 2;\r\n\tlet e\u{301} = 3;\r\n}\r\n";
    let expected = input
        .replace("let 漢 =", "let 漢   =")
        .replace("let e\u{301} =", "let e\u{301}    =");
    check(input, &expected, &config(""));
}
#[test]
fn literal_and_comment_contents_are_unchanged()
{
    let input = "fn f() {\n    let raw = r#\"= : spaces  here\"#;\n    let longer = b\"bytes  here\";\n    let character = '=';\n}\n";
    let output = format(input, &config("")).unwrap();
    assert!(output.contains("let raw       = r#\"= : spaces  here\"#;"));
    validate(input, &output, "test").unwrap();
}
#[test]
fn protected_regions_stay_identical_while_surroundings_can_align()
{
    for input in [
        "#[rustfmt::skip]\nfn f() {\n let a=1;\n let longer=2;\n}",
        "// rustfmt-next: off\nconst A: u8 = 1;\nconst LONG: u8 = 2;",
        "fn f() {\n let a = m!(x  y);\n let longer = 2;\n}",
    ]
    {
        check(
            input,
            &input.replace("let a = m!", "let a      = m!"),
            &config(""),
        );
    }
}
#[test]
fn complex_patterns_lifetimes_and_const_generics()
{
    let input = "fn f<const N: usize>() {\n    let (a, b) = (1, 2);\n    let [x, y] = [3, 4];\n\n    let a: &'static [u8; N] = value;\n    let longer: Option<&'static [u8; N]> = value;\n}\n";
    let output = format(input, &config("")).unwrap();
    assert!(output.contains("let (a, b) ="));
    assert!(output.contains("let a:      &'static [u8; N]"));
    validate(input, &output, "test").unwrap();
    assert_eq!(format(&output, &config("")).unwrap(), output);
}
#[test]
fn no_initializers_disabled_statics_and_single_line_declarations_are_skipped()
{
    let input = "static A: u8 = 1;\nstatic LONG: u64 = 2;\nfn f() { let a = 1; let longer = 2; }\nfn g() {\n    let a: u8;\n    let long: u8;\n}\n";
    check(input, input, &config("statics=false"));
}
#[test]
fn many_groups_are_deterministic()
{
    let mut input = String::from("fn f() {\n");
    for n in 0..2000
    {
        input.push_str(&format!("    let a_{n} = 0;\n    let longer_{n} = 1;\n\n"));
    }
    input.push_str("}\n");
    let output = format(&input, &config("")).unwrap();
    assert!(output.contains("let a_1999      = 0;"));
    assert_eq!(format(&output, &config("")).unwrap(), output);
}

#[test]
fn syntax_anchors_ignore_inner_equals_and_support_let_else()
{
    let input = "fn f() {\n    let a: &dyn Trait<Item = u8> = value;\n    let longer: &dyn Trait<Item = u8> = value;\n\n    let Some(x) = next() else { return; };\n    let Some(longer) = next() else { return; };\n}\n";
    let expected = input
        .replace("let a: &dyn", "let a:      &dyn")
        .replace("let Some(x) =", "let Some(x)      =");
    check(input, &expected, &config(""));
}

#[test]
fn generated_widths_and_existing_spacing_are_idempotent()
{
    for n in 1..=16
    {
        let short = "a".repeat(n);
        let long  = "b".repeat(n + 5);
        for whitespace in ["", " ", "    ", "\t"]
        {
            let input = format!(
                "fn f() {{\n    let {short}{whitespace}=0;\n    let {long}{whitespace}=1;\n}}\n"
            );
            let expected = format!("fn f() {{\n    let {short}      =0;\n    let {long} =1;\n}}\n");
            check(&input, &expected, &config(""));
        }
    }
}
