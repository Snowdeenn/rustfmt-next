//! Checked UTF-8 byte-range edits applied in a single forward pass.
use crate::Error;
use std::ops::Range;

#[derive(Debug, Clone)]
pub struct Edit
{
    pub range:       Range<usize>,
    pub replacement: String,
}

pub fn apply(source: &str, mut edits: Vec<Edit>, protected: &[Range<usize>],) -> Result<String, Error>
{
    edits.sort_by_key(|e| (e.range.start, e.range.end));
    let fail = |message: &str| Error::Validation
    {
        pass:    "text edits",
        message: message.into(),
    };
    let protected          = formatter_parser::merge_ranges(protected.to_vec());
    let mut end            = 0;
    let mut previous_start = None;
    for edit in &edits
    {
        let r = &edit.range;
        if r.start   > r.end
            || r.end > source.len()
            || !source.is_char_boundary(r.start)
            || !source.is_char_boundary(r.end)
        {
            return Err(fail("invalid UTF-8 byte range"));
        }
        if r.start < end
            || previous_start == Some(r.start)
        {
            return Err(fail("overlapping or ambiguous edits"));
        }
        if formatter_parser::intersects(r, &protected)
        {
            return Err(fail("edit touches protected code"));
        }
        end            = r.end;
        previous_start = Some(r.start);
    }
    let mut result = String::with_capacity(source.len());
    let mut offset = 0;
    for edit in edits
    {
        result.push_str(&source[offset..edit.range.start]);
        result.push_str(&edit.replacement);
        offset = edit.range.end;
    }
    result.push_str(&source[offset..]);
    Ok(result)
}

#[cfg(test)]
mod tests
{
    use super::*;
    fn e(start: usize, end: usize, s: &str) -> Edit
    {
        Edit
        {
            range:       start..end,
            replacement: s.into(),
        }
    }
    #[test]
    fn boundaries_and_overlap()
    {
        assert_eq!(
            apply("aéb", vec![e(3, 4, "c"), e(0, 1, "A")], &[]).unwrap(),
            "Aéc"
        );
        for edits in [
            vec![e(2, 3, "x")],
            vec![e(0, 8, "")],
            vec![e(0, 3, ""), e(1, 4, "")],
            vec![e(0, 0, "x"), e(0, 0, "y")],
        ]
        {
            assert!(apply("aéb", edits, &[]).is_err());
        }
        assert!(apply("abc", vec![e(1, 1, "x")], std::slice::from_ref(&(0..3))).is_err());
        assert_eq!(
            apply("abc", vec![], std::slice::from_ref(&(0..3))).unwrap(),
            "abc"
        );
    }
}

/// Apply one pass with mandatory input/output syntax and token checks.
/// Opaque tokens, skip/custom items and off/on intervals cannot be changed.
pub fn apply_validated(source: &str, edits: Vec<Edit>, pass: &'static str,) -> Result<String, Error>
{
    let tree = formatter_parser::parse(source)?;
    if edits.is_empty()
    {
        return Ok(source.into());
    }
    let protected = formatter_parser::formatting_ranges(source, &tree);
    let result    = apply(source, edits, &protected)?;
    crate::validate(source, &result, pass)?;
    Ok(result)
}

#[cfg(test)]
mod validation_tests
{
    use super::*;
    #[test]
    fn edits_validate_syntax_and_tokens()
    {
        let source = "fn f(){let x=1;}";
        let output = apply_validated(
            source,
            vec![Edit {
                range: 6..6,
                replacement: " ".into(),
            }],
            "spacing",
        )
            .unwrap();
        assert_eq!(output, "fn f() {let x=1;}");
        assert!(
            apply_validated(
                source,
                vec![Edit {
                    range: 13..14,
                    replacement: "2".into()
                }],
                "bad pass"
            )
            .is_err()
        );
        let source = "fn f(){ m!(a  b); }";
        assert_eq!(
            apply_validated(
                source,
                vec![Edit {
                    range: 6..6,
                    replacement: " ".into()
                }],
                "spacing"
            )
            .unwrap(),
            "fn f() { m!(a  b); }"
        );
        let inside_macro = source.find("a  b").unwrap() + 1;
        assert!(
            apply_validated(
                source,
                vec![Edit {
                    range: inside_macro..inside_macro,
                    replacement: " ".into()
                }],
                "spacing"
            )
            .is_err()
        );
    }
}
