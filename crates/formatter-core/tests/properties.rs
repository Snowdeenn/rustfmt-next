//! Generated safety and fixed-point properties (deterministic CI seed).
use formatter_config::Config;
use formatter_core::{
    edit::{Edit, apply},
    format, validate,
};
use proptest::prelude::*;
proptest! {
 #![proptest_config(ProptestConfig { cases:64, ..ProptestConfig::default() })]
 #[test]
 fn systems_preserves_values_and_reaches_fixed_point(names in prop::collection::vec("[a-z][a-z0-9_]{0,16}",2..12), values in prop::collection::vec(any::<u32>(),12)) {
    let mut source=String::from("fn f(){\n");
    for (name,value) in names.iter().zip(values) {source.push_str(&format!("    let v_{name}=0x{value:x}u32;\n"));}
    source.push_str("}\n");
    let mut c=Config::preset("systems").unwrap();c.backend.rustfmt=false;
    let out=format(&source,&c).unwrap();
    prop_assert_eq!(&format(&out,&c).unwrap(),&out);
    // The independently parsed numeric fingerprint must agree with the input.
    let a=formatter_parser::parse(&source).unwrap();let b=formatter_parser::parse(&out).unwrap();
    prop_assert_eq!(formatter_parser::numeric_fingerprint(&source,&a),formatter_parser::numeric_fingerprint(&out,&b));
 }
 #[test]
 fn allman_and_kr_never_change_significant_tokens(n in 1usize..30,style in prop_oneof![Just("Allman"),Just("KR"),Just("Stroustrup")]) {
    let source=format!("fn f(){{{} }}\n","if a {go();}else{wait();}".repeat(n));
    let c=Config::from_toml(&format!("[backend]\nrustfmt=false\n[braces]\ndefault='{style}'"),None).unwrap();
    let out=format(&source,&c).unwrap();validate(&source,&out,"property").unwrap();
    prop_assert_eq!(&format(&out,&c).unwrap(),&out);
 }
 #[test]
 fn checked_edits_preserve_unicode_boundaries(text in ".{0,80}",replacement in ".{0,20}") {
    let edit=Edit{range:0..text.len(),replacement:replacement.clone()};
    prop_assert_eq!(apply(&text,vec![edit],&[]).unwrap(),replacement);
    for byte in 0..text.len() {if !text.is_char_boundary(byte) {prop_assert!(apply(&text,vec![Edit{range:byte..byte,replacement:String::new()}],&[]).is_err(),"split UTF-8 boundary accepted");}}
 }
}
