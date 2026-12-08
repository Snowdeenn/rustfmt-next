use formatter_core::{validate, validate_rustfmt};

#[test]
fn accepts_optional_trailing_import_comma()
{
    validate_rustfmt("use a::{B,};", "use a::{B};").unwrap();
    validate_rustfmt("use a::{B};", "use a::{B,};").unwrap();
    assert!(validate("use a::{B,};", "use a::{B};", "strict pass").is_err());
}
#[test]
fn rejects_removed_import_element()
{
    assert!(validate_rustfmt("use a::{B, C};", "use a::{B};").is_err());
}
#[test]
fn rejects_tuple_changed_into_expression()
{
    assert!(validate_rustfmt("fn f(){let x=(1,);}", "fn f(){let x=(1);}").is_err());
}
#[test]
fn nested_lists_comments_and_nonfinal_commas()
{
    validate_rustfmt("use a::{b::{C,}, D,};", "use a::{b::{C}, D};").unwrap();
    validate_rustfmt("use a::{B, /* keep  */};", "use a::{B /* keep  */};").unwrap();
    assert!(validate_rustfmt("use a::{B, C};", "use a::{BC};").is_err());
    assert!(validate_rustfmt("use a::{B, C};", "use a::{C, B};").is_err());
}
#[test]
fn opaque_and_protected_contents_remain_strict()
{
    for (before, after) in [
        ("m!{use a::{B,};}", "m!{use a::{B};}"),
        (
            "// rustfmt-next: off\nuse a::{B,};",
            "// rustfmt-next: off\nuse a::{B};",
        ),
        (
            "#[rustfmt::skip]\nuse a::{B,};",
            "#[rustfmt::skip]\nuse a::{B};",
        ),
        (
            "fn f(){let s=\"use a::{B,};\";}",
            "fn f(){let s=\"use a::{B};\";}",
        ),
        ("use a::{B, /* old */};", "use a::{B /* new */};"),
        ("struct S { x:u8, }", "struct S { x:u8 }"),
    ]
    {
        assert!(validate_rustfmt(before, after).is_err(), "{before}");
    }
}

#[test]
fn diagnostic_points_to_original_removed_tuple_comma()
{
    let error = validate_rustfmt(
        "fn f(){\n    let x = (\n        value,\n    );\n}",
        "fn f(){let x=(value);}",
    )
        .unwrap_err()
        .to_string();
    assert!(error.contains("input 3:14"), "{error}");
    assert!(error.contains("output 1:20"), "{error}");
    assert!(error.contains("expected token \",\""), "{error}");
}

#[test]
fn protected_whitespace_diagnostic_points_inside_the_region()
{
    let before = "// rustfmt-next: off\nfn f(){\n let x = 1;\n}";
    let after  = "// rustfmt-next: off\nfn f(){\n  let x = 1;\n}";
    let error  = validate_rustfmt(before, after).unwrap_err().to_string();
    assert!(error.contains("input 3:2"), "{error}");
}

#[test]
fn safe_list_commas_do_not_relax_tuple_or_macro_validation()
{
    for (before, after) in [
        ("fn f(){call(value,);}", "fn f(){call(value);}"),
        ("fn f(x:u8,){}", "fn f(x:u8){}"),
        ("fn f(){let x=[value,];}", "fn f(){let x=[value];}"),
    ]
    {
        validate_rustfmt(before, after).unwrap();
        validate_rustfmt(after, before).unwrap();
    }
    for (before, after) in [
        ("fn f(){call((value,),);}", "fn f(){call((value));}"),
        ("type T=(u8,);", "type T=(u8);"),
        ("m!(call(value,));", "m!(call(value));"),
        ("fn f(){let x=[a,b,];}", "fn f(){let x=[a];}"),
    ]
    {
        assert!(validate_rustfmt(before, after).is_err());
    }
}

#[test]
fn struct_initializer_final_comma_is_optional_but_nested_tuple_is_not()
{
    validate_rustfmt("fn f(){let x=S{a:1,};}", "fn f(){let x=S{a:1};}").unwrap();
    assert!(validate_rustfmt("fn f(){let x=S{a:(1,),};}", "fn f(){let x=S{a:(1)};}").is_err());
}

#[test]
fn struct_pattern_final_comma_is_optional_but_nested_tuple_pattern_is_not()
{
    validate_rustfmt(
        "fn f(x:S){match x {S{a,}=>(),}}",
        "fn f(x:S){match x {S{a}=>(),}}",
    )
        .unwrap();
    assert!(
        validate_rustfmt(
            "fn f(x:S){match x {S{a:(v,),}=>(),}}",
            "fn f(x:S){match x {S{a:(v)}=>(),}}"
        )
        .is_err()
    );
}
