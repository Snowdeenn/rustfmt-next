use formatter_config::Config;
use formatter_core::{format, validate};
#[test]
fn struct_argument_aligns_to_its_argument_and_simple_receiver_stays_inline()
{
    let c=Config::from_toml("[backend]\nrustfmt=false\n[braces]\ndefault='Allman'\n[expressions]\nchain_layout='Auto'\n[functions]\narguments_layout='Preserve'",None)
        .unwrap();
    let source = "fn f(){\n    self\n        .resource(\n        name,\n        ResourceDesc::Buffer\n    {\n        size,\n        usage\n    },\n        false,\n        false\n    )\n}\n";
    let expected = "fn f()\n{\n    self.resource(\n        name,\n        ResourceDesc::Buffer\n        {\n            size,\n            usage\n        },\n        false,\n        false\n    )\n}\n";
    for layout in [
        formatter_config::Layout::Preserve,
        formatter_config::Layout::Auto,
    ]
    {
        let mut c = c.clone();
        c.functions.arguments_layout = layout;
        let out = format(source, &c).unwrap();
        assert_eq!(out, expected);
        validate(source, &out, "argument block").unwrap();
        assert_eq!(format(&out, &c).unwrap(), out);
    }
}
#[test]
fn nested_argument_blocks_remain_stable_with_tall_layout()
{
    let c=Config::from_toml("[backend]\nrustfmt=false\n[braces]\ndefault='Allman'\n[functions]\narguments_layout='Tall'",None)
        .unwrap();
    let source = "fn f(){outer(inner(S{x:1}), || {work();});}\n";
    let out    = format(source, &c).unwrap();
    assert!(
        out.contains("\n            S\n            {\n                x:1"),
        "{out}"
    );
    validate(source, &out, "nested args").unwrap();
    assert_eq!(format(&out, &c).unwrap(), out);
}

#[test]
fn constructor_followed_by_method_is_a_real_chain_not_an_atomic_receiver()
{
    let c=Config::from_toml("[general]\npreset='systems'\n[backend]\nrustfmt=false\n[functions]\narguments_layout='Auto'",None)
        .unwrap();
    let source = "impl Pass { fn declare(&self) -> PassDescriptor { let mut desc = PassDescriptor::new(format!(\"view {} phase {}\", self.view, self.phase.phase.0)).access(self.target, AccessKind::ColorLoad); }}\n";
    let out = format(source, &c).unwrap();
    assert_eq!(format(&out, &c).unwrap(), out);
    validate(source, &out, "constructor chain").unwrap();
}
