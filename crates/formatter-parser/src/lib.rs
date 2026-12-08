//! Tree-sitter parsing, conservative protected regions and token fingerprints.
use std::ops::Range;
use thiserror::Error;
use tree_sitter::{Node, Parser, Tree};

#[derive(Debug, Error)]
pub enum Error {
    #[error("cannot initialize Rust grammar: {0}")]
    Language(#[from] tree_sitter::LanguageError),
    #[error("parser did not return a tree")]
    Cancelled,
    #[error("Rust syntax error or unsupported syntax at {line}:{column} ({kind})")]
    Syntax {
        line: usize,
        column: usize,
        kind: String,
    },
}

thread_local! {
    static PARSER: std::cell::RefCell<Option<Parser>> = const { std::cell::RefCell::new(None) };
}
pub fn parse(source: &str) -> Result<Tree, Error>
{
    let tree = PARSER.with(|slot| -> Result<Tree, Error>
        {
            let mut slot = slot.borrow_mut();
            if slot.is_none()
            {
                let mut parser = Parser::new();
                parser.set_language(&tree_sitter_rust::LANGUAGE.into())?;
                *slot = Some(parser);
            }
            slot
                .as_mut()
                .unwrap()
                .parse(source, None)
                .ok_or(Error::Cancelled)
        })?;
    if tree.root_node().has_error()
    {
        let mut node = tree.root_node();
        loop
        {
            let mut cursor = node.walk();
            let next = node
                .children(&mut cursor)
                .find(|n| n.has_error() || n.is_missing());
            match next
            {
                Some(n) => node = n,
                None    => break,
            }
        }
        let point = node.start_position();
        return Err(Error::Syntax
            {
                line:   point.row + 1,
                column: point.column + 1,
                kind:   node.kind().into(),
            });
    }
    Ok(tree)
}

fn opaque(kind: &str) -> bool
{
    matches!(
        kind,
        "macro_invocation"
            | "macro_definition"
            | "attribute_item"
            | "inner_attribute_item"
            | "string_literal"
            | "raw_string_literal"
            | "char_literal"
            | "line_comment"
            | "block_comment"
    )
}

/// Each opaque node is compared byte-for-byte, including internal whitespace.
/// Punctuation jointness is recorded for Rust's multi-character operators.
pub fn fingerprint(source: &str, tree: &Tree) -> Vec<(String, bool)>
{
    fingerprint_ranges(source, token_ranges(tree, false))
}

/// Rustfmt may add/remove optional final commas in imports, calls, parameters
/// array expressions and named struct initializers/patterns. Tuples stay significant.
/// Macro token trees remain opaque, and all other commas remain significant.
pub fn rustfmt_fingerprint(source: &str, tree: &Tree) -> Vec<(String, bool)>
{
    fingerprint_ranges(source, token_ranges(tree, true))
}

/// Source ranges in the same order as the corresponding fingerprint.
pub fn token_ranges(tree: &Tree, rustfmt: bool) -> Vec<Range<usize>>
{
    let mut ranges = Vec::new();
    visit_tokens(tree.root_node(), &mut ranges);
    if !rustfmt
    {
        return ranges;
    }
    let optional: std::collections::BTreeSet<_> = nodes(tree)
        .into_iter()
        .filter(|n|
        {
            if n.kind() != ","
                || n
                    .parent()
                    .is_none_or(|p|
                {
                    !matches!(
                        p.kind(),
                        "use_list"
                            | "arguments"
                            | "parameters"
                            | "array_expression"
                            | "field_initializer_list"
                            | "struct_pattern"
                    )
                })
            {
                return false;
            }
            let mut next = n.next_sibling();
            while let Some(node) = next
            {
                if !node.is_extra()
                {
                    return matches!(node.kind(), "}" | ")" | "]");
                }
                next = node.next_sibling();
            }
            false
        })
        .map(|n| n.start_byte())
        .collect();
    ranges.retain(|r| !optional.contains(&r.start));
    ranges
}

fn fingerprint_ranges(source: &str, ranges: Vec<Range<usize>>) -> Vec<(String, bool)>
{
    let mut previous: Option<Range<usize>> = None;
    ranges
        .into_iter()
        .map(|range|
        {
            let text = &source[range.clone()];
            let text = if text.starts_with("//")
                && source.as_bytes().get(range.end) == Some(&b'\n')
            {
                text.strip_suffix('\r').unwrap_or(text)
            }
            else
            {
                text
            };
            let joint = previous
                .as_ref()
                .is_some_and(|p|
                {
                    let left = &source[p.clone()];
                    let pair = format!(
                    "{}{}",
                    left.chars().last().unwrap_or(' '),
                    text.chars().next().unwrap_or(' ')
                );
                    p.end
                    == range.start
                    && matches!(
                        pair.as_str(),
                        "::" | "->"
                            | "=>"
                            | ".."
                            | ".="
                            | "&&"
                            | "||"
                            | "<<"
                            | ">>"
                            | "<="
                            | ">="
                            | "=="
                            | "!="
                            | "+="
                            | "-="
                            | "*="
                            | "/="
                            | "%="
                            | "&="
                            | "|="
                            | "^="
                            | "'_"
                    )
                });
            previous = Some(range);
            (text.into(), joint)
        })
        .collect()
}
fn visit_tokens(node: Node<'_>, ranges: &mut Vec<Range<usize>>)
{
    let mut cursor = node.walk();
    loop
    {
        let n = cursor.node();
        if (opaque(n.kind())
            || n.child_count() == 0)
            && n.end_byte() > n.start_byte()
        {
            ranges.push(n.byte_range());
        }
        if !opaque(n.kind())
            && cursor.goto_first_child()
        {
            continue;
        }
        loop
        {
            if cursor.goto_next_sibling()
            {
                break;
            }
            if !cursor.goto_parent()
            {
                return;
            }
        }
    }
}

/// Backend preprocessing is disabled for the entire file when opaque syntax or
/// explicit protection is present. This also covers rustfmt::skip and custom attributes.
pub fn requires_preservation(tree: &Tree, source: &str) -> bool
{
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop()
    {
        if matches!(
            node.kind(),
            "macro_invocation" | "macro_definition" | "attribute_item" | "inner_attribute_item"
        )
        {
            return true;
        }
        if matches!(node.kind(), "line_comment" | "block_comment")
            && source[node.byte_range()].contains("rustfmt-next:")
        {
            return true;
        }
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    false
}

/// Ranges that targeted edits must not touch.
pub fn protected_ranges(tree: &Tree) -> Vec<Range<usize>>
{
    let mut result = Vec::new();
    let mut stack  = vec![tree.root_node()];
    while let Some(node) = stack.pop()
    {
        if opaque(node.kind())
        {
            result.push(node.byte_range());
        }
        else
        {
            let mut cursor = node.walk();
            stack.extend(node.children(&mut cursor));
        }
    }
    result.sort_by_key(|r| r.start);
    result
}

/// Traverse without descending into opaque token trees, literals or comments.
pub fn nodes(tree: &Tree) -> Vec<Node<'_>>
{
    let mut result = Vec::new();
    let mut cursor = tree.walk();
    loop
    {
        let node = cursor.node();
        result.push(node);
        if !opaque(node.kind())
            && cursor.goto_first_child()
        {
            continue;
        }
        loop
        {
            if cursor.goto_next_sibling()
            {
                break;
            }
            if !cursor.goto_parent()
            {
                return result;
            }
        }
    }
}

/// Protected byte regions, including skip items and off/on directives.
/// Familiar built-in attributes remain opaque but do not freeze their item.
/// Unknown (potentially procedural) attributes conservatively freeze the item.
pub fn formatting_ranges(source: &str, tree: &Tree) -> Vec<Range<usize>>
{
    let mut ranges = protected_ranges(tree);
    let comment_terminators: std::collections::BTreeSet<_> = nodes(tree)
        .into_iter()
        .filter(|n|
        {
            n.kind()
            == "line_comment"
            && source[n.byte_range()].ends_with('\r')
            && source.as_bytes().get(n.end_byte())
            == Some(&b'\n')
        })
        .map(|n| n.end_byte())
        .collect();
    for range in &mut ranges
    {
        if comment_terminators.contains(&range.end)
        {
            range.end -= 1;
        }
    }
    let all           = nodes(tree);
    let mut off       = None;
    let mut off_depth = 0usize;
    for node in all
    {
        if matches!(node.kind(), "attribute_item" | "inner_attribute_item")
        {
            let text: String = source[node.byte_range()]
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            // The inner/outer marker changes the attribute's scope, not its name.
            // Keep the original attribute bytes protected in both cases.
            let body = text
                .strip_prefix("#![")
                .or_else(|| text.strip_prefix("#["))
                .and_then(|body| body.strip_suffix(']'))
                .unwrap_or("");
            let name_end = body
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(body.len());
            let (name, arguments) = body.split_at(name_end);
            let builtin =
                (arguments.is_empty()
                || arguments.starts_with('(')
                || arguments.starts_with('='))
                && matches!(
                        name,
                        "repr"
                            | "cfg"
                            | "allow"
                            | "warn"
                            | "deny"
                            | "forbid"
                            | "expect"
                            | "inline"
                            | "cold"
                            | "must_use"
                            | "test"
                            | "doc"
                            | "non_exhaustive"
                            | "track_caller"
                            | "no_std"
                            | "no_main"
                            | "recursion_limit"
                            | "type_length_limit"
                            | "crate_name"
                            | "crate_type"
                    );
            let standard_derive = body
                .strip_prefix("derive(")
                .and_then(|s| s.strip_suffix(')'))
                .is_some_and(|traits|
                {
                    !traits.is_empty()
                    && traits
                        .split(',')
                        .filter(|name| !name.is_empty())
                        .all(|name|
                        {
                            matches!(
                                    name,
                                    "Debug"
                                        | "Clone"
                                        | "Copy"
                                        | "Default"
                                        | "PartialEq"
                                        | "Eq"
                                        | "PartialOrd"
                                        | "Ord"
                                        | "Hash"
                                )
                        })
                });
            if !standard_derive
                && !builtin
            {
                let mut next = node.next_named_sibling();
                while let Some(n) = next
                {
                    if !matches!(
                        n.kind(),
                        "attribute_item" | "line_comment" | "block_comment"
                    )
                    {
                        ranges.push(node.start_byte()..n.end_byte());
                        break;
                    }
                    next = n.next_named_sibling();
                }
                // Inner custom attributes can apply to the entire enclosing module.
                if node.kind() == "inner_attribute_item"
                {
                    ranges.push(node.parent().unwrap().byte_range());
                }
            }
        }
        if node.kind() == "line_comment"
        {
            match source[node.byte_range()].trim()
            {
                "// rustfmt-next: off" =>
                {
                    if off.is_none()
                    {
                        off = Some(node.start_byte());
                    }
                    off_depth += 1;
                }
                "// rustfmt-next: on" if off_depth > 0 =>
                {
                    off_depth -= 1;
                    if off_depth == 0
                        && let Some(start) = off.take()
                    {
                        ranges.push(
                            start
                                ..node.end_byte()
                                  - usize::from(source[node.byte_range()].ends_with('\r')),
                        );
                    }
                }
                _ =>
                {
                }
            }
        }
    }
    if let Some(start) = off
    {
        ranges.push(start..source.len());
    }
    merge_ranges(ranges)
}

pub fn merge_ranges(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>>
{
    ranges.sort_by_key(|r| (r.start, r.end));
    let mut result: Vec<Range<usize>> = Vec::new();
    for range in ranges
    {
        if let Some(last) = result.last_mut()
            && range.start < last.end
        {
            last.end = last.end.max(range.end);
            continue;
        }
        result.push(range);
    }
    result
}

pub fn intersects(range: &Range<usize>, protected: &[Range<usize>]) -> bool
{
    let i = protected.partition_point(|p| p.end <= range.start);
    protected
        .get(i)
        .is_some_and(|p| p.start < range.end || range.is_empty() && p.start < range.start)
}

/// Decompose a Rust integer without changing radix, digits or type suffix.
pub fn integer_parts(text: &str) -> Option<(&str, &str, &str)>
{
    let (prefix, radix) = if text.starts_with("0x")
    {
        (2, 16)
    }
    else if text.starts_with("0b")
    {
        (2, 2)
    }
    else if text.starts_with("0o")
    {
        (2, 8)
    }
    else
    {
        (0, 10)
    };
    let end = text[prefix..]
        .find(|c: char| c != '_' && !c.is_digit(radix))
        .map_or(text.len(), |i| prefix + i);
    let digits = &text[prefix..end];
    if !digits
        .chars()
        .any(|c| c != '_')
    {
        return None;
    }
    Some((&text[..prefix], digits, &text[end..]))
}

pub fn numeric_fingerprint(source: &str, tree: &Tree) -> Vec<(String, bool)>
{
    let mut tokens = fingerprint(source, tree);
    // Exact token matches are replaced only for literal nodes, never identifiers.
    let integers: std::collections::BTreeSet<_> = nodes(tree)
        .into_iter()
        .filter(|n| n.kind() == "integer_literal")
        .map(|n| &source[n.byte_range()])
        .collect();
    for (text, _) in &mut tokens
    {
        if integers.contains(text.as_str())
            && let Some((prefix, digits, suffix)) = integer_parts(text)
        {
            *text = format!(
                "{prefix}:{}:{suffix}",
                digits.replace('_', "").to_ascii_lowercase()
            );
        }
    }
    tokens
}

#[cfg(test)]
mod tests
{
    use super::*;
    #[test]
    fn grammar()
    {
        for source in [
            "",
            "// empty\r\n",
            "async fn f<'a, const N: usize>(x: &'a [u8; N]) { let _ = async { x }.await; }",
            "fn café() { let s = c\"hi\"; let r = r#\"raw\"#; }",
        ]
        {
            parse(source).unwrap();
        }
        assert!(parse("fn broken( {").is_err());
    }
    #[test]
    fn protections()
    {
        for source in [
            "m! { a   b }",
            "#[rustfmt::skip]\nfn f(){}",
            "// rustfmt-next: off\nfn f(){}",
            "macro_rules! x { () => {} }",
        ]
        {
            let tree = parse(source).unwrap();
            assert!(requires_preservation(&tree, source));
        }
    }
    #[test]
    fn tokens_and_jointness()
    {
        let fp = |s: &str| fingerprint(s, &parse(s).unwrap());
        assert_eq!(fp("fn f(){let x=1;}"), fp("fn f() { let x = 1; }"));
        assert_ne!(fp("fn f(){let x=1;}"), fp("fn f(){let x=2;}"));
        assert_ne!(fp("fn f(){let _=\"a b\";}"), fp("fn f(){let _=\"ab\";}"));
        assert_ne!(fp("type X = A<B<C>>;"), fp("type X = A<B<C> >;"));
    }
}
