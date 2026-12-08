//! Token-preserving wrapping and operator layout. Parentheses are never removed.
use crate::{Error, edit, support::*};
use formatter_config::{Config, Layout, OperatorIndent, OperatorPosition};
use formatter_parser::{formatting_ranges, nodes, parse};
use std::collections::BTreeMap;
use tree_sitter::Node;

pub(crate) fn run(source: &str, c: &Config) -> Result<String, Error>
{
    let source = binary(source, c)?;
    let source = chains(&source, c)?;
    operands(&source, c)
}
pub(crate) fn lists(source: &str, c: &Config) -> Result<String, Error>
{
    if c.functions.arguments_layout      == Layout::Preserve
        && c.functions.parameters_layout == Layout::Preserve
        && c.braces.default              == formatter_config::BraceStyle::Preserve
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    let mut edits = Edits::default();
    let nl        = newline(source, c);
    for node in nodes(&tree)
    {
        let mode = match node.kind()
        {
            "arguments" => c.functions.arguments_layout,
            "parameters" | "closure_parameters" => c.functions.parameters_layout,
            _ => continue,
        };
        let preserve_multiline_arguments = mode
                                           == Layout::Preserve
                                           && node.kind()
                                           == "arguments"
                                           && c.braces.default
                                           != formatter_config::BraceStyle::Preserve
                                           && source[node.byte_range()].contains('\n');
        if (mode == Layout::Preserve
            && !preserve_multiline_arguments)
            || frozen(node, &protected)
        {
            continue;
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        if children.len() <= 2
        {
            continue;
        }
        // Turning column alignment off must also undo padding from earlier runs.
        if matches!(node.kind(), "parameters" | "closure_parameters")
            && !c.alignment.function_parameters
        {
            for parameter in &children
            {
                if parameter.kind()
                   == "parameter"
                   && !parameter
                       .child_by_field_name("pattern")
                       .is_some_and(|p| p.kind() == "self")
                    && let (Some(colon), Some(ty)) = (
                        token(*parameter, ":"),
                        parameter.child_by_field_name("type"),
                    )
                {
                    edits.gap(
                        source,
                        colon.end_byte()..ty.start_byte(),
                        " ".into(),
                        &protected,
                    );
                }
            }
        }
        if mode == Layout::Auto
        {
            let can_compact = children[1..children.len() - 1]
                .iter()
                .all(|n|
                {
                    !matches!(
                    n.kind(),
                    "line_comment" | "block_comment" | "attribute_item"
                )
                    && !source[n.byte_range()].contains(['\n', '\r'])
                });
            let mut compact = String::new();
            for (i, child) in children.iter().enumerate()
            {
                if i > 0
                    && children[i - 1].kind() == ","
                    && i < children.len() - 1
                {
                    compact.push(' ');
                }
                compact.push_str(&source[child.byte_range()]);
            }
            let end = source[node.end_byte()..]
                .find('\n')
                .map_or(source.len(), |i| node.end_byte() + i);
            let preview = format!(
                "{}{}{}",
                &source[line_start(source, node.start_byte())..node.start_byte()],
                compact,
                &source[node.end_byte()..end]
            );
            if can_compact
                && width(preview.trim_end_matches('\r'), 0, c.general.tab_spaces) <= c.general.max_width
            {
                for pair in children.windows(2)
                {
                    let gap =
                        if pair[0].kind() == ","
                            && pair[1].id() != children.last().unwrap().id()
                    {
                        " "
                    }
                    else
                    {
                        ""
                    };
                    edits.gap(
                        source,
                        pair[0].end_byte()..pair[1].start_byte(),
                        gap.into(),
                        &protected,
                    );
                }
                continue;
            }
        }
        let base         = layout_depth(node) * c.general.tab_spaces;
        let inner        = indent(base + c.general.tab_spaces, c);
        let mut previous = children[0].end_byte();
        for child in &children[1..children.len() - 1]
        {
            if child.is_named()
                && (!preserve_multiline_arguments
                || source[previous..child.start_byte()].contains('\n'))
            {
                edits.gap(
                    source,
                    previous..child.start_byte(),
                    format!("{nl}{inner}"),
                    &protected,
                );
            }
            previous = child.end_byte();
        }
        if !preserve_multiline_arguments
            || source[previous..children.last().unwrap().start_byte()].contains('\n')
        {
            edits.gap(
                source,
                previous..children.last().unwrap().start_byte(),
                format!("{nl}{}", indent(base, c)),
                &protected,
            );
        }
    }
    edit::apply_validated(source, edits.finish(), "list wrapping")
}
fn collect_binary<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>)
{
    if node.kind() == "parenthesized_expression"
    {
        if let Some(inner) = node.named_child(0)
        {
            collect_binary(inner, out);
        }
        return;
    }
    if node.kind() != "binary_expression"
    {
        return;
    }
    if let Some(left) = node.child_by_field_name("left")
    {
        collect_binary(left, out);
    }
    out.push(node);
    if let Some(right) = node.child_by_field_name("right")
    {
        collect_binary(right, out);
    }
}
// Plan whitespace-only compaction. Comments, multiline literals and multiline
// calls are barriers; never flatten their contents or remove parentheses.
fn compact_condition(node: Node<'_>, source: &str, gaps: &mut Vec<(std::ops::Range<usize>, String)>,) -> Option<String>
{
    if node.kind() == "binary_expression"
    {
        let left  = node.child_by_field_name("left")?;
        let op    = node.child_by_field_name("operator")?;
        let right = node.child_by_field_name("right")?;
        for gap in [
            left.end_byte()..op.start_byte(),
            op.end_byte()..right.start_byte(),
        ]
        {
            if !source[gap.clone()].chars().all(char::is_whitespace)
            {
                return None;
            }
            gaps.push((gap, " ".into()));
        }
        let left  = compact_condition(left, source, gaps)?;
        let right = compact_condition(right, source, gaps)?;
        return Some(format!("{left} {} {right}", &source[op.byte_range()]));
    }
    if node.kind() == "parenthesized_expression"
    {
        let inner = node.named_child(0)?;
        let open  = token(node, "(")?;
        let close = token(node, ")")?;
        for gap in [
            open.end_byte()..inner.start_byte(),
            inner.end_byte()..close.start_byte(),
        ]
        {
            if !source[gap.clone()].chars().all(char::is_whitespace)
            {
                return None;
            }
            gaps.push((gap, String::new()));
        }
        return Some(format!("({})", compact_condition(inner, source, gaps)?));
    }
    let text = &source[node.byte_range()];
    (!text.contains(['\n', '\r'])).then(|| text.to_owned())
}
fn binary(source: &str, c: &Config) -> Result<String, Error>
{
    if c.expressions.binary_operator_position == OperatorPosition::Preserve
        && c.expressions.condition_layout     == Layout::Preserve
        && c.expressions.if_spacing.is_none()
        && !(c.alignment.enabled
             && (c.alignment.binary_operators
             || c.alignment.multiline_conditions))
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    let mut edits = Edits::default();
    let nl        = newline(source, c);
    for root in nodes(&tree)
    {
        if root.kind()
           == "if_expression"
           && c.expressions.if_spacing.is_some()
           && !frozen(root, &protected)
            && let (Some(keyword), Some(condition)) =
                (token(root, "if"), root.child_by_field_name("condition"))
        {
            edits.gap(
                source,
                keyword.end_byte()..condition.start_byte(),
                " ".repeat(c.expressions.if_spacing.unwrap()),
                &protected,
            );
        }
        if root.kind() != "binary_expression"
            || frozen(root, &protected)
        {
            continue;
        }
        let mut outer = root;
        while let Some(parent) = outer.parent()
            && parent.kind() == "parenthesized_expression"
        {
            outer = parent;
        }
        if outer
            .parent()
            .is_some_and(|p| p.kind() == "binary_expression")
        {
            continue;
        }
        let condition = outer
            .parent()
            .is_some_and(|p| matches!(p.kind(), "if_expression" | "while_expression"));
        let mut operators = Vec::new();
        collect_binary(root, &mut operators);
        let logical_condition = condition
                                && operators
                                    .iter()
                                    .any(|n|
            {
                n
                    .child_by_field_name("operator")
                    .is_some_and(|op| matches!(&source[op.byte_range()], "&&" | "||"))
            });
        let auto_condition = condition && c.expressions.condition_layout == Layout::Auto;
        if auto_condition
            && !logical_condition
        {
            let mut gaps = Vec::new();
            if let Some(compact) = compact_condition(outer, source, &mut gaps)
            {
                let prefix = &source[line_start(source, outer.start_byte())..outer.start_byte()];
                let end = source[outer.end_byte()..]
                    .find('\n')
                    .map_or(source.len(), |i| outer.end_byte() + i);
                let preview = format!("{prefix}{compact}{}", &source[outer.end_byte()..end]);
                if width(preview.trim_end_matches('\r'), 0, c.general.tab_spaces) <= c.general.max_width
                {
                    for (gap, replacement) in gaps
                    {
                        edits.gap(source, gap, replacement, &protected);
                    }
                    continue;
                }
            }
        }
        let vertical = condition
                       && (auto_condition
                       || matches!(
                    c.expressions.condition_layout,
                    Layout::Vertical | Layout::Tall
                )
                       || c.alignment.enabled
                       && c.alignment.multiline_conditions);
        let mut position = c.expressions.binary_operator_position;
        if position                           == OperatorPosition::Preserve
            && (vertical
            || condition
            && c.expressions.condition_layout == Layout::Auto
            || c.alignment.enabled
            && c.alignment.binary_operators)
        {
            position = OperatorPosition::Leading;
        }
        if position == OperatorPosition::Preserve
        {
            continue;
        }
        let segment = &source[line_start(source, root.start_byte())..root.end_byte()];
        if !vertical
            && !segment.contains('\n')
            && width(segment, 0, c.general.tab_spaces) <= c.general.max_width
        {
            continue;
        }
        let base = width(
            base_indent(source, root.start_byte()),
            0,
            c.general.tab_spaces,
        );
        let col = if condition
            || c.expressions.binary_operator_indent == OperatorIndent::Fixed
        {
            base + c.general.tab_spaces
        }
        else
        {
            width(
                &source[line_start(source, root.start_byte())..root.start_byte()],
                0,
                c.general.tab_spaces,
            )
        };
        let continuation = indent(col, c);
        for node in operators
        {
            let (Some(left), Some(op), Some(right)) = (
                node.child_by_field_name("left"),
                node.child_by_field_name("operator"),
                node.child_by_field_name("right"),
            ) else
            {
                continue;
            };
            if logical_condition
                && !matches!(&source[op.byte_range()], "&&" | "||")
            {
                if auto_condition
                {
                    let mut gaps = Vec::new();
                    if let Some(compact) = compact_condition(node, source, &mut gaps)
                        && width(&compact, col, c.general.tab_spaces) <= c.general.max_width
                    {
                        for (gap, replacement) in gaps
                        {
                            edits.gap(source, gap, replacement, &protected);
                        }
                    }
                }
                continue;
            }
            let before = left.end_byte()..op.start_byte();
            let after  = op.end_byte()..right.start_byte();
            if !source[before.clone()].chars().all(char::is_whitespace)
                || !source[after.clone()].chars().all(char::is_whitespace)
            {
                continue;
            }
            let (pre, post) = if position == OperatorPosition::Leading
            {
                (format!("{nl}{continuation}"), " ".into())
            }
            else
            {
                (" ".into(), format!("{nl}{continuation}"))
            };
            edits.gap(source, before, pre, &protected);
            edits.gap(source, after, post, &protected);
        }
    }
    edit::apply_validated(source, edits.finish(), "binary operators and conditions")
}
fn chain_root(mut node: Node<'_>) -> Node<'_>
{
    while let Some(p) = node.parent()
    {
        let is_base = match p.kind()
        {
            "call_expression" => p
                .child_by_field_name("function")
                .is_some_and(|n| n.id() == node.id()),
            "field_expression" => p
                .child_by_field_name("value")
                .is_some_and(|n| n.id() == node.id()),
            "await_expression" => true,
            _                  => false,
        };
        if !is_base
        {
            break;
        }
        node = p;
    }
    node
}
fn chains(source: &str, c: &Config) -> Result<String, Error>
{
    if c.expressions.chain_layout == Layout::Preserve
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    let mut edits = Edits::default();
    let nl        = newline(source, c);
    for node in nodes(&tree)
    {
        if !matches!(node.kind(), "field_expression" | "await_expression")
            || frozen(node, &protected)
        {
            continue;
        }
        let root = chain_root(node);
        // A multiline argument list is not itself a method chain. Keep a
        // fitting receiver.method head together, including after older output.
        if c.expressions.chain_layout
           == Layout::Auto
           && root.kind()
           == "call_expression"
           && root
               .child_by_field_name("function")
               .is_some_and(|n| n.id() == node.id())
            && let (Some(value), Some(dot), Some(field)) = (
                node.child_by_field_name("value"),
                token(node, "."),
                node.child_by_field_name("field"),
            )
        {
            let head = format!(
                "{}{}",
                &source[line_start(source, value.start_byte())..value.end_byte()],
                &source[dot.start_byte()..field.end_byte()]
            );
            if !matches!(value.kind(), "call_expression" | "await_expression")
                && !source[value.byte_range()].contains('\n')
                && width(&head, 0, c.general.tab_spaces) <= c.general.max_width
            {
                edits.gap(
                    source,
                    value.end_byte()..dot.start_byte(),
                    String::new(),
                    &protected,
                );
                continue;
            }
        }
        let text = &source[line_start(source, root.start_byte())..root.end_byte()];
        if c.expressions.chain_layout == Layout::Auto
            && !text.contains('\n')
            && width(text, 0, c.general.tab_spaces) <= c.general.max_width
        {
            continue;
        }
        let Some(dot) = token(node, ".") else
        {
            continue;
        };
        let previous = source[..dot.start_byte()].trim_end().len();
        let base = width(
            base_indent(source, root.start_byte()),
            0,
            c.general.tab_spaces,
        )
                   + c.general.tab_spaces;
        edits.gap(
            source,
            previous..dot.start_byte(),
            format!("{nl}{}", indent(base, c)),
            &protected,
        );
    }
    edit::apply_validated(source, edits.finish(), "method chains")
}
fn operands(source: &str, c: &Config) -> Result<String, Error>
{
    if !c.alignment.enabled
        || !c.alignment.binary_operands
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    type OperandAnchor = (std::ops::Range<usize>, usize, usize);
    let mut groups: BTreeMap<(usize, String), Vec<OperandAnchor>> = BTreeMap::new();
    for node in nodes(&tree)
    {
        if node.kind() != "binary_expression"
            || frozen(node, &protected)
        {
            continue;
        }
        let (Some(left), Some(op)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("operator"),
        ) else
        {
            continue;
        };
        let gap = left.end_byte()..op.start_byte();
        if !source[gap.clone()]
            .bytes()
            .all(|b| matches!(b, b' ' | b'\t'))
        {
            continue;
        }
        let mut root = node;
        while let Some(p) = root.parent()
        {
            if !matches!(p.kind(), "binary_expression" | "parenthesized_expression")
            {
                break;
            }
            root = p;
        }
        let col = width(
            &source[line_start(source, gap.start)..gap.start],
            0,
            c.general.tab_spaces,
        );
        groups
            .entry((root.id(), source[op.byte_range()].into()))
            .or_default()
            .push((gap, col, node.start_position().row));
    }
    let mut edits = Edits::default();
    for group in groups.values()
    {
        if group.len() < c.alignment.groups.minimum_group_size
            || group
                .windows(2)
                .any(|p| p[0].2 == p[1].2)
        {
            continue;
        }
        let target = group
            .iter()
            .map(|g| g.1)
            .max()
            .unwrap()
                     + 1;
        if group
            .iter()
            .any(|g| target - g.1 - 1 > c.alignment.groups.max_padding)
        {
            continue;
        }
        let fits = group
            .iter()
            .all(|(gap, _, _)|
            {
                let end = source[gap.end..]
                    .find('\n')
                    .map_or(source.len(), |i| gap.end + i);
                width(
                    source[gap.end..end].trim_end_matches('\r'),
                    target,
                    c.general.tab_spaces,
                )
                <= c.general.max_width
            });
        if c.alignment.groups.respect_max_width
            && !fits
        {
            continue;
        }
        for (gap, col, _) in group
        {
            edits.gap(source, gap.clone(), " ".repeat(target - col), &protected);
        }
    }
    edit::apply_validated(source, edits.finish(), "binary operand alignment")
}
