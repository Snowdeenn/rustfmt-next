use formatter_config::Config;
use formatter_core::{format, validate};

fn config(extra: &str) -> Config
{
    Config::from_toml(&format!(
        "[general]\npreset='systems'\nmax_width=120\n[backend]\nrustfmt=false\n[expressions]\ncondition_layout='Auto'\nif_spacing=1\n{extra}"
    ), None)
        .unwrap()
}
fn fixed(source: &str, c: &Config) -> String
{
    let out = format(source, c).unwrap();
    validate(source, &out, "auto conditions").unwrap();
    assert_eq!(format(&out, c).unwrap(), out);
    out
}

#[test]
fn simple_conditions_rejoin_even_with_multiline_alignment_enabled()
{
    for condition in [
        "size\n            == 0",
        "(size\n            == 0)",
        "((size\n            == 0))",
        "size\n            + 1 == limit",
    ]
    {
        for keyword in ["if", "while"]
        {
            for nl in ["\n", "\r\n"]
            {
                let source = format!(
                    "fn f()\n{{\n    {keyword} {condition}\n    {{\n        go();\n    }}\n}}\n"
                )
                    .replace('\n', nl);
                let out      = fixed(&source, &config(""));
                let expected = condition.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(out.contains(&format!("{keyword} {expected}{nl}")), "{out}");
            }
        }
    }
}

#[test]
fn logical_chains_wrap_even_when_short_and_keep_comparisons_together()
{
    for position in ["Leading", "Trailing"]
    {
        let c      = config(&format!("binary_operator_position='{position}'"));
        let source = "fn f()\n{\n    if size\n        == 0 && ready || count > 1\n    {\n        go();\n    }\n}\n";
        let out    = fixed(source, &c);
        assert!(out.contains("if size == 0"), "{out}");
        assert!(out.contains("count > 1"), "{out}");
        if position == "Leading"
        {
            assert!(
                out.contains("\n        && ready\n        || count > 1"),
                "{out}"
            );
        }
        else
        {
            assert!(
                out.contains("if size == 0 &&\n        ready ||\n        count > 1"),
                "{out}"
            );
        }
    }
    let out = fixed(
        "fn f()\n{\n    if ready && (size == 0 || count > 1)\n    {\n        go();\n    }\n}\n",
        &config(""),
    );
    assert!(
        out.contains("\n        && (size == 0\n        || count > 1)"),
        "{out}"
    );
}

#[test]
fn width_comments_and_protected_regions_prevent_unsafe_compaction()
{
    let mut c = config("");
    c.general.max_width = 40;
    let out = fixed(
        "fn f()\n{\n    if a_very_long_variable_name == another_long_variable_name\n    {\n        go();\n    }\n}\n",
        &c,
    );
    assert!(
        out.contains("\n        == another_long_variable_name"),
        "{out}"
    );
    for condition in [
        "size // keep exactly\n        == 0",
        "size /* keep exactly */\n        == 0",
        "text == \"first\nsecond\"",
    ]
    {
        let source = format!("fn f()\n{{\n    if {condition}\n    {{\n        go();\n    }}\n}}\n");
        let out    = fixed(&source, &config(""));
        if condition.starts_with("text")
        {
            assert!(out.contains("\"first\nsecond\""), "{out}");
        }
        else
        {
            assert!(out.contains(condition), "{out}");
        }
    }
    let source = "#[rustfmt::skip]\nfn f(){if size\n == 0 {go();}}\n";
    assert_eq!(fixed(source, &config("")), source);
}

#[test]
fn auto_conditions_stabilize_with_rustfmt_backend_and_respect_full_line_width()
{
    let source = "fn f()\n{\n    if size\n        == 0\n    {\n        go();\n    }\n    if ready && count > 1\n    {\n        go();\n    }\n}\n";
    let mut c = config("");
    c.backend.rustfmt = true;
    let out = fixed(source, &c);
    assert!(out.contains("if size == 0\n"), "{out}");
    assert!(out.contains("if ready\n        && count > 1"), "{out}");

    c.backend.rustfmt = false;
    let source = "fn f()\n{\n    if buffer_size\n        == 0\n    {\n        go();\n    }\n}\n";
    c.general.max_width = 23;
    // Includes indentation and the `if ` prefix.
    assert!(fixed(source, &c).contains("if buffer_size == 0\n"));
    c.general.max_width = 22;
    assert!(fixed(source, &c).contains("if buffer_size\n        == 0"));
}
