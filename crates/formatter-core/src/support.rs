//! Shared layout helpers; all emitted edits are whitespace-only and protected-aware.
use crate::edit::Edit;
use formatter_config::Config;
use std::{collections::BTreeMap, ops::Range};
use tree_sitter::Node;
use unicode_width::UnicodeWidthStr;

pub fn width(text: &str, initial: usize, tabs: usize) -> usize
{
    let mut col = initial;
    for (i, part) in text.split('\t').enumerate()
    {
        if i > 0
        {
            col += tabs - col % tabs;
        }
        col += UnicodeWidthStr::width(part);
    }
    col
}
pub fn line_start(source: &str, at: usize) -> usize
{
    source[..at]
        .rfind('\n')
        .map_or(0, |p| p + 1)
}
pub fn base_indent(source: &str, at: usize) -> &str
{
    let tail = &source[line_start(source, at)..];
    &tail[..tail
        .find(|c| c != ' ' && c != '\t')
        .unwrap_or(tail.len())]
}
pub fn newline(source: &str, config: &Config) -> &'static str
{
    match config.general.newline_style
    {
        formatter_config::NewlineStyle::Windows => "\r\n",
        formatter_config::NewlineStyle::Preserve if source.contains("\r\n") => "\r\n",
        _ => "\n",
    }
}
pub fn indent(columns: usize, config: &Config) -> String
{
    if config.general.hard_tabs
    {
        format!(
            "{}{}",
            "\t".repeat(columns / config.general.tab_spaces),
            " ".repeat(columns % config.general.tab_spaces)
        )
    }
    else
    {
        " ".repeat(columns)
    }
}
pub fn container(kind: &str) -> bool
{
    matches!(
        kind,
        "block"
            | "declaration_list"
            | "field_declaration_list"
            | "enum_variant_list"
            | "match_block"
            | "field_initializer_list"
    )
}
pub fn depth(node: Node<'_>) -> usize
{
    let mut parent = node.parent();
    let mut count  = 0;
    while let Some(p) = parent
    {
        if container(p.kind())
        {
            count += 1;
        }
        parent = p.parent();
    }
    count
}
/// Layout depth also includes hanging call/parameter lists around a block.
pub fn layout_depth(node: Node<'_>) -> usize
{
    let mut parent = node.parent();
    let mut count  = depth(node);
    while let Some(p) = parent
    {
        if matches!(p.kind(), "arguments" | "parameters" | "closure_parameters")
        {
            count += 1;
        }
        parent = p.parent();
    }
    count
}
pub fn token<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>>
{
    let mut c = node.walk();
    node
        .children(&mut c)
        .find(|n| n.kind() == kind)
}
pub fn frozen(node: Node<'_>, protected: &[Range<usize>]) -> bool
{
    let at = node.start_byte();
    let i  = protected.partition_point(|p| p.end <= at);
    protected
        .get(i)
        .is_some_and(|p| p.start <= at && p.end >= node.end_byte())
}
#[derive(Default)]
pub struct Edits(BTreeMap<(usize, usize), String>);
impl Edits
{
    pub fn gap(&mut self, source: &str, mut range: Range<usize>, replacement: String, protected: &[Range<usize>],)
    {
        // Tree-sitter includes CR in a line-comment node. Treat the adjacent
        // unprotected CR+LF as one delimiter, never append a second CR.
        if range.start > 0
            && source.as_bytes()[range.start - 1] == b'\r'
            && source.as_bytes().get(range.start) == Some(&b'\n')
            && !formatter_parser::intersects(&(range.start - 1..range.start), protected)
        {
            range.start -= 1;
        }
        if source[range.clone()]
            .bytes()
            .all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
            && !formatter_parser::intersects(&range, protected)
            && source[range.clone()] != replacement
        {
            self.0.insert((range.start, range.end), replacement);
        }
    }
    pub fn finish(self) -> Vec<Edit>
    {
        self
            .0
            .into_iter()
            .map(|((start, end), replacement)| Edit
            {
                range: start..end,
                replacement,
            })
            .collect()
    }
}
