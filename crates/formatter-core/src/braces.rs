//! Brace placement by syntax construction, with no token reconstruction.
use crate::{Error, edit, support::*};
use formatter_config::{BraceStyle, Config};
use formatter_parser::{formatting_ranges, nodes, parse};
use tree_sitter::Node;

fn style(node: Node<'_>, config: &Config) -> BraceStyle
{
    let b = &config.braces;
    let Some(owner) = node.parent() else
    {
        return BraceStyle::Preserve;
    };
    let selected = match owner.kind()
    {
        "function_item" =>
        {
            let method = owner
                .parent()
                .and_then(|n| n.parent())
                .is_some_and(|n| matches!(n.kind(), "impl_item" | "trait_item"));
            if method
            {
                b.methods.or(b.functions)
            }
            else
            {
                b.functions
            }
        }
        "struct_item"                => b.structures,
        "union_item"                 => b.unions,
        "enum_item" | "enum_variant" => b.enumerations,
        "impl_item"                  => b.implementations,
        "trait_item"                 => b.traits,
        "mod_item"                   => b.modules,
        "foreign_mod_item"           => b.extern_blocks,
        "if_expression"              => b.if_expressions,
        "else_clause"                => b.else_expressions,
        "for_expression"             => b.for_loops,
        "while_expression"           => b.while_loops,
        "loop_expression"            => b.loop_expressions,
        "match_expression"           => b.match_expressions,
        "match_arm"                  => b.match_arm_blocks,
        "struct_expression"          => b.struct_literals,
        "unsafe_block"               => b.unsafe_blocks,
        "async_block"                => b.async_blocks,
        "const_block"                => b.const_blocks,
        "closure_expression"         => b.closures,
        _                            => b.anonymous_blocks,
    };
    selected.unwrap_or(b.default)
}

pub(crate) fn run(source: &str, config: &Config) -> Result<String, Error>
{
    let b = &config.braces;
    if b.default == BraceStyle::Preserve
        && [
            b.functions,
            b.methods,
            b.structures,
            b.unions,
            b.enumerations,
            b.implementations,
            b.traits,
            b.modules,
            b.extern_blocks,
            b.if_expressions,
            b.else_expressions,
            b.for_loops,
            b.while_loops,
            b.loop_expressions,
            b.match_expressions,
            b.match_arm_blocks,
            b.struct_literals,
            b.unsafe_blocks,
            b.async_blocks,
            b.const_blocks,
            b.closures,
            b.anonymous_blocks,
        ]
            .iter()
            .all(|s| s.is_none_or(|v| v == BraceStyle::Preserve))
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    let mut edits = Edits::default();
    let nl        = newline(source, config);
    for node in nodes(&tree)
    {
        if frozen(node, &protected)
        {
            continue;
        }
        if node.kind() == "else_clause"
        {
            let s = config
                .braces
                .else_expressions
                .unwrap_or(config.braces.default);
            if s == BraceStyle::Preserve
            {
                continue;
            }
            let start    = node.start_byte();
            let previous = source[..start].trim_end().len();
            let replacement = if s == BraceStyle::KR
            {
                " ".into()
            }
            else
            {
                format!(
                    "{nl}{}",
                    indent(layout_depth(node) * config.general.tab_spaces, config)
                )
            };
            edits.gap(source, previous..start, replacement, &protected);
        }
        if !container(node.kind())
        {
            continue;
        }
        let s = style(node, config);
        if s == BraceStyle::Preserve
        {
            continue;
        }
        let (Some(open), Some(close)) = (token(node, "{"), token(node, "}")) else
        {
            continue;
        };
        let base     = layout_depth(node) * config.general.tab_spaces;
        let previous = source[..open.start_byte()].trim_end().len();
        // A standalone anonymous brace already starts its own construct.
        if previous > 0
        {
            let previous_node = tree
                .root_node()
                .descendant_for_byte_range(previous - 1, previous);
            let line_comment = previous_node.is_some_and(|n|
                {
                    n.kind()
                    == "line_comment"
                    || n
                        .parent()
                        .is_some_and(|p| p.kind() == "line_comment")
                });
            let replacement = if s == BraceStyle::Allman
            {
                format!("{nl}{}", indent(base, config))
            }
            else
            {
                " ".into()
            };
            if !line_comment
                || s == BraceStyle::Allman
            {
                // Anonymous blocks after a statement belong on a fresh line too.
                let anonymous = node
                    .parent()
                    .is_some_and(|p| matches!(p.kind(), "block" | "expression_statement"));
                edits.gap(
                    source,
                    previous..open.start_byte(),
                    if anonymous
                    {
                        format!("{nl}{}", indent(base, config))
                    }
                    else
                    {
                        replacement
                    },
                    &protected,
                );
            }
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        let meaningful: Vec<_> = children
            .iter()
            .copied()
            .filter(|n| n.start_byte() >= open.end_byte() && n.end_byte() <= close.start_byte())
            .collect();
        if meaningful.is_empty()
        {
            let replacement = if s == BraceStyle::Allman
            {
                format!("{nl}{}", indent(base, config))
            }
            else
            {
                String::new()
            };
            edits.gap(
                source,
                open.end_byte()..close.start_byte(),
                replacement,
                &protected,
            );
            continue;
        }
        let mut previous = open.end_byte();
        for child in meaningful
        {
            if child.is_named()
            {
                let old = &source[previous..child.start_byte()];
                let lines = old
                    .bytes()
                    .filter(|b| *b == b'\n')
                    .count()
                    .max(1);
                edits.gap(
                    source,
                    previous..child.start_byte(),
                    format!(
                        "{}{}",
                        nl.repeat(lines),
                        indent(base + config.general.tab_spaces, config)
                    ),
                    &protected,
                );
            }
            previous = child.end_byte();
        }
        edits.gap(
            source,
            previous..close.start_byte(),
            format!("{nl}{}", indent(base, config)),
            &protected,
        );
    }
    edit::apply_validated(source, edits.finish(), "brace placement")
}
