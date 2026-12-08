use formatter_config::{AssignmentOperatorAnchor, Config};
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
    let output = format(source, config)
        .unwrap_or_else(|error| panic!("{error}\n{source}"));
    assert_eq!(output, expected);
    validate(source, &output, "phase 2 test").unwrap();
    assert_eq!(format(&output, config).unwrap(), output);
}
fn columns(source: &str, marker: &str) -> Vec<usize>
{
    source
        .lines()
        .filter_map(|line| line.find(marker))
        .collect()
}
fn same_columns(source: &str, marker: &str, count: usize)
{
    let cols = columns(source, marker);
    assert_eq!(cols.len(), count, "{source}");
    assert!(cols.windows(2).all(|pair| pair[0] == pair[1]), "{source}");
}
#[test]
fn full_phase2_golden_fixture()
{
    check(
        include_str!("fixtures/phase2.input.rs"),
        include_str!("fixtures/phase2.expected.rs"),
        &config(""),
    );
}
#[test]
fn static_mutability_and_visibility()
{
    let input = "static A: u8 = 1;\npub static mut LONG: u64 = 2;\n";
    let out   = format(input, &config("")).unwrap();
    let type_columns: Vec<_> = out
        .lines()
        .map(|line| line.rfind('u').unwrap())
        .collect();
    assert_eq!(type_columns[0], type_columns[1]);
    same_columns(&out, "=", 2);
    check(input, &out, &config(""));
    check(input, input, &config("statics=false"));
}
#[test]
fn functions_methods_trait_declarations_closures_and_pointers()
{
    let groups = [
        "fn f(\n    a: u32,\n    longer: &'static [u8],\n) {}\n",
        "impl S {\n    fn f(\n        &mut self,\n        a: u32,\n        longer: &'static [u8],\n    ) {}\n}\n",
        "trait S {\n    fn f(\n        &self,\n        a: u32,\n        longer: &'static [u8],\n    );\n}\n",
        "type Callback = fn(\n    a: u32,\n    longer: &'static [u8],\n);\n",
        "fn f() {\n    let closure = |\n        a: u32,\n        longer: &'static [u8]\n    | a;\n}\n",
    ];
    for input in groups
    {
        let expected = input.replace("a: u32", "a:      u32");
        check(input, &expected, &config(""));
        check(input, input, &config("function_parameters=false"));
    }
}
#[test]
fn every_self_receiver_is_preserved_including_typed_self()
{
    for receiver in [
        "self",
        "&self",
        "&mut self",
        "self: Box<Self>",
        "mut self: Box<Self>",
    ]
    {
        let input = format!(
            "impl S {{\n    fn f(\n        {receiver},\n        a: u32,\n        longer: u32,\n    ) {{}}\n}}\n"
        );
        let expected = input.replace("a: u32", "a:      u32");
        check(&input, &expected, &config(""));
    }
}
#[test]
fn parameter_patterns_generics_lifetimes_and_variadic_barriers()
{
    let input = "fn f<'a, const N: usize>(\n    (a, b): (u32, u32),\n    longer_name: &'a [u8; N],\n) {}\nunsafe extern \"C\" {\n    fn varargs(\n        a: u32,\n        longer: u32,\n        ...\n    );\n}\n";
    let expected = input
        .replace("(a, b): (u32", "(a, b):      (u32")
        .replace("a: u32", "a:      u32");
    check(input, &expected, &config(""));
}
#[test]
fn struct_union_and_enum_named_fields()
{
    for input in [
        "struct S<T> {\n    pub a: T,\n    pub longer: [u8; 8],\n}\n",
        "union S {\n    pub a: u32,\n    pub longer: u64,\n}\n",
        "enum E {\n    Named {\n        a: u32,\n        longer: u64,\n    },\n    Tuple(u32, u64),\n}\n",
    ]
    {
        let expected = input
            .replace("a: T", "a:      T")
            .replace("a: u32", "a:      u32");
        check(input, &expected, &config(""));
        check(input, input, &config("struct_fields=false"));
    }
}
#[test]
fn struct_initializers_shorthand_and_update_are_kept()
{
    let input = "fn f() {\n    let s = S {\n        a: one(),\n        longer: two(),\n        shorthand,\n        x: three(),\n        other: four(),\n        ..base\n    };\n}\n";
    let expected = input
        .replace("a: one", "a:      one")
        .replace("x: three", "x:     three");
    check(input, &expected, &config(""));
    check(input, input, &config("struct_initializers=false"));
}
#[test]
fn assignment_operators_have_equals_and_start_policies()
{
    let input = "fn f() {\n    a = 1;\n    longer += 2;\n    bits <<= 3;\n}\n";
    check(
        input,
        "fn f() {\n    a       = 1;\n    longer += 2;\n    bits  <<= 3;\n}\n",
        &config(""),
    );
    check(
        input,
        "fn f() {\n    a      = 1;\n    longer += 2;\n    bits   <<= 3;\n}\n",
        &config("assignment_operator_anchor='Start'"),
    );
}
#[test]
fn all_compound_operators_remain_whole_and_in_order()
{
    let operators = [
        "=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<=", ">>=",
    ];
    let mut input = String::from("fn f() {\n");
    for (i, operator) in operators.iter().enumerate()
    {
        input.push_str(&format!("    value_{i} {operator} rhs({i});\n"));
    }
    input.push_str("}\n");
    let output = format(&input, &config("")).unwrap();
    same_columns(&output, "=", operators.len());
    validate(&input, &output, "all operators").unwrap();
    let mut start = config("");
    start.alignment.assignment_operator_anchor = AssignmentOperatorAnchor::Start;
    let out = format(&input, &start).unwrap();
    let cols: Vec<_> = out
        .lines()
        .filter(|l| l.contains("rhs"))
        .zip(operators)
        .map(|(line, op)| line.find(op).unwrap())
        .collect();
    assert!(cols.windows(2).all(|p| p[0] == p[1]));
    check(&input, &out, &start);
}
#[test]
fn disabled_assignment_categories_split_groups()
{
    let input = "fn f() {\n    a = 1;\n    longer += 2;\n    b = 3;\n    longest -= 4;\n}\n";
    check(input, input, &config("compound_assignments=false"));
    check(input, input, &config("assignments=false"));
    let input = "fn f() {\n    a += 1;\n    longer <<= 2;\n}\n";
    check(input, input, &config("compound_assignments=false"));
}
#[test]
fn assignment_lvalues_and_nested_assignments()
{
    let input = "fn f() {\n    registers.control = first();\n    registers.address_lo = second();\n\n    data[index()] = third();\n    *pointer = fourth();\n}\n";
    let expected = input
        .replace("control =", "control    =")
        .replace("*pointer =", "*pointer      =");
    check(input, &expected, &config(""));
    let inner = "fn f() {\n    outer = inner = 1;\n    longer = inner = 2;\n}\n";
    check(inner, &inner.replace("outer =", "outer  ="), &config(""));
}
#[test]
fn enum_discriminants_and_implicit_variant_barriers()
{
    let input    = "enum E {\n    A = 1 << 0,\n    Longer = 1 << 1,\n    Implicit,\n    X = 9,\n}\n";
    let expected = input.replace("A =", "A      =");
    check(input, &expected, &config(""));
    check(input, input, &config("enum_discriminants=false"));
}
#[test]
fn match_guards_or_patterns_destructuring_and_inline_blocks()
{
    let input = "fn f(x: E) {\n    match x {\n        E::A | E::B => one(),\n        E::C { x, y } if x == y => two(),\n        _ => { three() },\n    }\n}\n";
    let output = format(input, &config("")).unwrap();
    same_columns(&output, "=>", 3);
    assert!(output.contains("if x == y"));
    check(input, &output, &config(""));
    check(input, input, &config("match_arms=false"));
}
#[test]
fn multiline_matches_values_types_and_assignment_headers()
{
    let input = "fn f(x: u32) {\n    match x {\n        0 => {\n            one();\n        }\n        100 => two(),\n    }\n    short = {\n        one()\n    };\n    longer = two();\n}\n";
    check(input, input, &config(""));
    let expected = input
        .replace("        0 =>", "        0   =>")
        .replace("short =", "short  =");
    check(
        input,
        &expected,
        &config("[alignment.groups]\nbreak_on_multiline=false"),
    );
    let multiline_headers = "struct S {\n    a:\n        u32,\n    longer: u64,\n}\nfn f() {\n    array[\n        index\n    ] = 1;\n    longer = 2;\n}\n";
    check(
        multiline_headers,
        multiline_headers,
        &config("[alignment.groups]\nbreak_on_multiline=false"),
    );
}
#[test]
fn comments_blank_lines_and_syntax_scopes_are_barriers()
{
    let input = "struct S {\n    a: u8,\n    // table |  keep\n    longest: u8,\n\n    z: u8,\n}\nstruct T {\n    other: u8,\n}\nfn f() {\n    a = 1; // keep  exactly\n    longer = 2;\n}\n";
    check(input, input, &config(""));
}
#[test]
fn line_comments_after_list_elements_break_groups()
{
    let input    = "struct S {\n    a: u8, // comment\n    longest: u8,\n    x: u8,\n}\n";
    let expected = input.replace("x: u8", "x:       u8");
    check(input, &expected, &config(""));
}
#[test]
fn unicode_crlf_and_tabs_apply_to_fields_and_operators()
{
    let input = "struct S {\r\n\t漢: u8,\r\n\tlong: u8,\r\n}\r\nfn f() {\r\n\t漢 += 1;\r\n\tlong = 2;\r\n}\r\n";
    let expected = input
        .replace("漢: u8", "漢:   u8")
        .replace("漢 +=", "漢  +=");
    check(input, &expected, &config(""));
}
#[test]
fn width_padding_and_group_size_apply_to_all_new_categories()
{
    let examples = [
        "struct S {\n    a: u8,\n    longer: u8,\n}\n",
        "fn f(\n    a: u8,\n    longer: u8,\n) {}\n",
        "fn f() {\n    a += 1;\n    longer = 2;\n}\n",
        "enum E {\n    A = 1,\n    Longer = 2,\n}\n",
        "fn f(x: u32) {\n    match x {\n        0 => 1,\n        10000 => 2,\n    };\n}\n",
        "fn f() {\n    let s = S {\n        a: 1,\n        longer: 2,\n    };\n}\n",
        "static A: u8 = 1;\nstatic LONGER: u64 = 2;\n",
    ];
    for input in examples
    {
        check(input, input, &config("[alignment.groups]\nmax_padding=0"));
        check(
            input,
            input,
            &config("[alignment.groups]\nminimum_group_size=3"),
        );
    }
    let input      = "struct S {\n    a: VeryLongTypeName,\n    long_name: u8,\n}\n";
    let mut narrow = config("");
    narrow.general.max_width = 25;
    check(input, input, &narrow);
    narrow.alignment.groups.respect_max_width = false;
    let out = format(input, &narrow).unwrap();
    assert!(out.contains("a:         VeryLongTypeName"));
    check(input, &out, &narrow);
}
#[test]
fn protected_attributes_macros_directives_and_literals_are_preserved()
{
    for prefix in ["#[repr(C)]\n", "// rustfmt-next: off\n"]
    {
        let input = format!("{prefix}struct S {{\n    a: u8,\n    longer: u8,\n}}\n");
        let expected = if prefix.starts_with("#[repr")
        {
            input.replace("a: u8", "a:      u8")
        }
        else
        {
            input.clone()
        };
        check(&input, &expected, &config(""));
    }
    let input = "fn f() {\n    a = m!(  x );\n    longer = 2;\n}\n";
    check(input, &input.replace("a = m!", "a      = m!"), &config(""));
    let input = "fn f() {\n    x = r#\"=>  : =\"#;\n    longer = r#\"keep  spacing\"#;\n}\n";
    check(input, &input.replace("x =", "x      ="), &config(""));
}
#[test]
fn single_line_lists_and_unnamed_parameters_are_preserved()
{
    let input = "struct S { a: u8, longer: u8 }\ntype Callback = fn(\n    u8,\n    u64,\n);\nfn f(a: u8, longer: u8) {}\nenum E { A = 1, Longer = 2 }\n";
    check(input, input, &config(""));
}

#[test]
fn original_and_formatted_phase2_fixture_compile_with_rustc()
{
    let source    = include_str!("fixtures/phase2.input.rs");
    let formatted = format(source, &config("")).unwrap();
    let dir       = tempfile::tempdir().unwrap();
    for (name, code) in [("original", source), ("formatted", formatted.as_str())]
    {
        let file = dir.path().join(format!("{name}.rs"));
        std::fs::write(&file, code).unwrap();
        let output = std::process::Command::new("rustc")
            .args([
                "--edition=2024",
                "--crate-type=lib",
                "--emit=metadata",
                "--out-dir",
            ])
            .arg(dir.path())
            .arg(file)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn generated_groups_have_identical_anchor_columns()
{
    for n in 1..=12
    {
        let short = "a".repeat(n);
        let long  = "b".repeat(n + 4);
        for whitespace in ["", " ", "  ", "\t"]
        {
            let fields = format!(
                "struct S {{\n    {short}:{whitespace}u32,\n    {long}:{whitespace}u64,\n}}\n"
            );
            let expected = format!("struct S {{\n    {short}:     u32,\n    {long}: u64,\n}}\n");
            check(&fields, &expected, &config(""));
            let assignments = format!(
                "fn f() {{\n    {short}{whitespace}+=1;\n    {long}{whitespace}<<=2;\n}}\n"
            );
            let out = format(&assignments, &config("")).unwrap();
            same_columns(&out, "=", 2);
            check(&assignments, &out, &config(""));
        }
    }
}

#[test]
fn tail_assignment_and_multiline_type_starts()
{
    let input = "fn f() {\n    a = 1;\n    longer = 2\n}\n";
    check(input, &input.replace("a =", "a      ="), &config(""));
    let input = "struct S {\n    a: (\n        u32,\n        u64,\n    ),\n    longer: u8,\n}\n";
    check(input, input, &config(""));
    check(
        input,
        &input.replace("a: (", "a:      ("),
        &config("[alignment.groups]\nbreak_on_multiline=false"),
    );
}
