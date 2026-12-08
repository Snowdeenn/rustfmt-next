//! Syntax-aware vertical alignment of consecutive sibling syntax nodes.
use crate::{
    Error,
    edit::{self, Edit},
};
use formatter_config::{AssignmentOperatorAnchor, Config, MixedLocalTypes};
use formatter_parser::{formatting_ranges, intersects, parse};
use std::ops::Range;
use tree_sitter::Node;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category
{
    Local,
    Constant,
    Static,
    Parameter,
    Field,
    Initializer,
    Assignment,
    Discriminant,
    MatchArm,
}
impl Category
{
    fn comma_separated(self) -> bool
    {
        matches!(
            self,
            Self::Parameter | Self::Field | Self::Initializer | Self::Discriminant
        )
    }
}
struct Candidate
{
    category:      Category,
    start:         usize,
    end:           usize,
    last_row:      usize,
    first_row:     usize,
    line_start:    usize,
    line_end:      usize,
    anchor:        usize,
    anchor_offset: usize,
    anchor_gap:    Range<usize>,
    type_gap:      Option<Range<usize>>,
    type_end:      Option<usize>,
}

// Tab stops are relative to the beginning of the line, not the current token.
fn column(text: &str, initial: usize, tabs: usize) -> usize
{
    let mut result   = initial;
    let mut segments = text.split('\t').peekable();
    while let Some(segment) = segments.next()
    {
        result += UnicodeWidthStr::width(segment);
        if segments.peek().is_some()
        {
            result += tabs - result % tabs;
        }
    }
    result
}
fn horizontal(text: &str) -> bool
{
    text
        .bytes()
        .all(|b| matches!(b, b' ' | b'\t'))
}

// Direct child lookup avoids confusing punctuation inside patterns/types/values
// with the delimiter owned by this syntax node.
fn token<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>>
{
    let mut cursor = node.walk();
    node
        .children(&mut cursor)
        .find(|n| n.kind() == kind)
}
fn before(node: Node<'_>, delimiter: Node<'_>) -> Option<usize>
{
    let mut cursor = node.walk();
    node
        .children(&mut cursor)
        .filter(|n| !n.is_extra() && n.end_byte() <= delimiter.start_byte())
        .last()
        .map(|n| n.end_byte())
}

fn candidate(node: Node<'_>, source: &str, config: &Config) -> Option<Candidate>
{
    let a                 = &config.alignment;
    let mut type_gap      = None;
    let mut type_end      = None;
    let mut anchor_offset = 0;
    let (category, gap) = match node.kind()
    {
        "let_declaration" | "const_item" | "static_item" =>
        {
            let category = match node.kind()
            {
                "let_declaration" if a.local_variables => Category::Local,
                "const_item" if a.constants => Category::Constant,
                "static_item" if a.statics => Category::Static,
                _ => return None,
            };
            node.child_by_field_name("value")?;
            let equals = token(node, "=")?;
            if let Some(ty) = node.child_by_field_name("type")
            {
                let colon = token(node, ":")?;
                let gap   = colon.end_byte()..ty.start_byte();
                if !horizontal(&source[gap.clone()])
                {
                    return None;
                }
                type_gap = Some(gap);
                type_end = Some(ty.end_byte());
            }
            (category, before(node, equals)?..equals.start_byte())
        }
        "parameter" | "field_declaration" | "field_initializer" =>
        {
            let category = match node.kind()
            {
                "parameter" if a.function_parameters =>
                {
                    // Include explicitly typed self receivers in the preservation rule.
                    if node.child_by_field_name("pattern")?.kind() == "self"
                    {
                        return None;
                    }
                    Category::Parameter
                }
                "field_declaration" if a.struct_fields => Category::Field,
                "field_initializer" if a.struct_initializers => Category::Initializer,
                _ => return None,
            };
            let colon = token(node, ":")?;
            let value = node.child_by_field_name(if category == Category::Initializer
                {
                    "value"
                }
                else
                {
                    "type"
                })?;
            (category, colon.end_byte()..value.start_byte())
        }
        "enum_variant" if a.enum_discriminants =>
        {
            node.child_by_field_name("value")?;
            let equals = token(node, "=")?;
            (
                Category::Discriminant,
                before(node, equals)?..equals.start_byte(),
            )
        }
        "match_arm" if a.match_arms =>
        {
            let arrow = token(node, "=>")?;
            (
                Category::MatchArm,
                node.child_by_field_name("pattern")?.end_byte()..arrow.start_byte(),
            )
        }
        "expression_statement" | "assignment_expression" | "compound_assignment_expr" =>
        {
            let mut expression = if node.kind() == "expression_statement"
            {
                node.named_child(0)?
            }
            else
            {
                // Exclude nested assignments and expression contexts such as argument lists.
                if node.parent()?.kind() != "block"
                {
                    return None;
                }
                node
            };
            // The grammar associates assignment chains to the left. Align the
            // first assignment in source order without touching the inner ones.
            while let Some(left) = expression.child_by_field_name("left")
            {
                if !matches!(
                    left.kind(),
                    "assignment_expression" | "compound_assignment_expr"
                )
                {
                    break;
                }
                expression = left;
            }
            let operator = match expression.kind()
            {
                "assignment_expression" if a.assignments => token(expression, "=")?,
                "compound_assignment_expr" if a.compound_assignments =>
                {
                    expression.child_by_field_name("operator")?
                }
                _ => return None,
            };
            if a.assignment_operator_anchor == AssignmentOperatorAnchor::Equals
            {
                anchor_offset = operator.end_byte() - operator.start_byte() - 1;
            }
            (
                Category::Assignment,
                expression.child_by_field_name("left")?.end_byte()..operator.start_byte(),
            )
        }
        _ => return None,
    };
    if a.groups.break_on_multiline
        && node.start_position().row != node.end_position().row
    {
        return None;
    }
    if !horizontal(&source[gap.clone()])
    {
        return None;
    }
    let start = node.start_byte();
    let line_start = source[..start]
        .rfind('\n')
        .map_or(0, |p| p + 1);
    // Only one candidate per physical line; do not reflow or move any tokens.
    if !horizontal(&source[line_start..start])
        || source[start..gap.end].contains(['\n', '\r'])
    {
        return None;
    }
    let line_end = source[gap.end..]
        .find('\n')
        .map_or(source.len(), |p| gap.end + p);
    Some(Candidate
        {
            category,
            start,
            end:       node.end_byte(),
            last_row:  node.end_position().row,
            first_row: node.start_position().row,
            line_start,
            line_end,
            anchor: gap.end,
            anchor_offset,
            anchor_gap: gap,
            type_gap,
            type_end,
        })
}

fn compatible(previous: &Candidate, next: &Candidate, source: &str, config: &Config) -> bool
{
    let mut gap = &source[previous.end..next.start];
    if previous.category.comma_separated()
    {
        // List separators are outside named nodes in the Rust grammar.
        gap = gap.trim_start_matches([' ', '\t']);
        if let Some(rest) = gap.strip_prefix(',')
        {
            gap = rest;
        }
    }
    previous.category
    == next.category
    && next.first_row
    > previous.last_row
    && gap
        .bytes()
        .all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
    && (!config.alignment.groups.break_on_blank_line
    || next.first_row
    == previous.last_row
    + 1)
    && (previous.category
    != Category::Local
    || config.alignment.mixed_local_types
    == MixedLocalTypes::Together
    || previous.type_gap.is_some()
    == next.type_gap.is_some())
}

fn group_edits(group: &[Candidate], source: &str, config: &Config, edits: &mut Vec<Edit>)
{
    let a = &config.alignment;
    if group.len() < a.groups.minimum_group_size
    {
        return;
    }
    let tabs = config.general.tab_spaces;
    // In a mixed group, only '=' is aligned: untyped declarations have no type anchor.
    let align_types = group
        .iter()
        .all(|c| c.type_gap.is_some())
                      && (matches!(group[0].category, Category::Constant | Category::Static)
                      || a.local_variable_types);
    let type_target = if align_types
    {
        group
            .iter()
            .map(|c|
            {
                column(
                    &source[c.line_start..c.type_gap.as_ref().unwrap().start],
                    0,
                    tabs,
                )
            })
            .max()
            .unwrap()
        + 1
    }
    else
    {
        0
    };
    let prefix_columns: Vec<_> = group
        .iter()
        .map(|c|
        {
            if align_types
            {
                column(
                    &source[c.type_gap.as_ref().unwrap().end..c.type_end.unwrap()],
                    type_target,
                    tabs,
                )
            }
            else
            {
                column(&source[c.line_start..c.anchor_gap.start], 0, tabs) + c.anchor_offset
            }
        })
        .collect();
    let anchor_target = prefix_columns.iter().max().unwrap() + 1;
    let mut pending   = Vec::new();
    for (c, prefix) in group.iter().zip(prefix_columns)
    {
        let anchor_spaces = anchor_target - prefix;
        let type_spaces = if align_types
        {
            let gap = c.type_gap.as_ref().unwrap();
            type_target - column(&source[c.line_start..gap.start], 0, tabs)
        }
        else
        {
            1
        };
        // Compare with canonical one-space gaps, never with existing padding.
        // This keeps the acceptance decision invariant on repeated formatting.
        if anchor_spaces - 1 + type_spaces - 1 > a.groups.max_padding
        {
            return;
        }
        let suffix = source[c.anchor..c.line_end].trim_end_matches('\r');
        if a.groups.respect_max_width
            && column(suffix, anchor_target - c.anchor_offset, tabs) > config.general.max_width
        {
            return;
        }
        if align_types
        {
            push_edit(
                source,
                c.type_gap.clone().unwrap(),
                type_spaces,
                &mut pending,
            );
        }
        push_edit(source, c.anchor_gap.clone(), anchor_spaces, &mut pending);
    }
    edits.extend(pending);
}
fn push_edit(source: &str, range: Range<usize>, spaces: usize, edits: &mut Vec<Edit>)
{
    let replacement = " ".repeat(spaces);
    if source[range.clone()] != replacement
    {
        edits.push(Edit
            {
                range,
                replacement
            });
    }
}

pub(crate) fn run(source: &str, config: &Config) -> Result<String, Error>
{
    if !config.alignment.enabled
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    let mut edits = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(parent) = stack.pop()
    {
        let mut group  = Vec::new();
        let mut cursor = parent.walk();
        for child in parent.named_children(&mut cursor)
        {
            if let Some(next) = Some(child)
                .and_then(|n| candidate(n, source, config))
                .filter(|c|
                {
                    !intersects(&c.anchor_gap, &protected)
                    && c
                        .type_gap
                        .as_ref()
                        .is_none_or(|r| !intersects(r, &protected))
                })
            {
                if group
                    .last()
                    .is_some_and(|prev| !compatible(prev, &next, source, config))
                {
                    group_edits(&group, source, config, &mut edits);
                    group.clear();
                }
                group.push(next);
            }
            else
            {
                group_edits(&group, source, config, &mut edits);
                group.clear();
            }
            // Protected nodes are never traversed, even when they contain Rust-like text.
            if !matches!(
                child.kind(),
                "string_literal"
                    | "raw_string_literal"
                    | "char_literal"
                    | "line_comment"
                    | "block_comment"
            )
            {
                stack.push(child);
            }
        }
        group_edits(&group, source, config, &mut edits);
    }
    edit::apply_validated(source, edits, "vertical alignment")
}
