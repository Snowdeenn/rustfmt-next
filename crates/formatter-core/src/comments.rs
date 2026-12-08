//! Trailing comment alignment preserves every byte inside comments.
use crate::{Error, edit, support::*};
use formatter_config::Config;
use formatter_parser::{formatting_ranges, nodes, parse};
pub(crate) fn run(source: &str, c: &Config) -> Result<String, Error>
{
    if !c.comments.align_trailing
        && !(c.alignment.enabled && c.alignment.trailing_comments)
    {
        return Ok(source.into());
    }
    let tree         = parse(source)?;
    let protected    = formatting_ranges(source, &tree);
    let mut groups   = Vec::new();
    let mut group    = Vec::new();
    let mut previous = None;
    for node in nodes(&tree)
    {
        if node.kind() != "line_comment"
        {
            continue;
        }
        let start  = node.start_byte();
        let ls     = line_start(source, start);
        let before = &source[ls..start];
        let end    = before.trim_end_matches([' ', '\t']).len() + ls;
        if end == ls
            || source[node.byte_range()].starts_with("///")
            || source[node.byte_range()].starts_with("//!")
        {
            if !group.is_empty()
            {
                groups.push(std::mem::take(&mut group));
            }
            previous = None;
            continue;
        }
        let key = (node.start_position().row, node.parent().map(|p| p.id()));
        if previous.is_some_and(|(row, parent)| row + 1 != key.0 || parent != key.1)
        {
            groups.push(std::mem::take(&mut group));
        }
        group.push((
            end..start,
            width(&source[ls..end], 0, c.general.tab_spaces),
            node.end_byte(),
        ));
        previous = Some(key);
    }
    groups.push(group);
    let mut edits = Edits::default();
    for group in groups
    {
        if group.len() < c.alignment.groups.minimum_group_size
        {
            continue;
        }
        let target = group.iter().map(|g| g.1).max().unwrap() + 1;
        if group
            .iter()
            .any(|(gap, col, end)|
            {
                target
                - col
                - 1
                > c.alignment.groups.max_padding
                || width(&source[gap.end..*end], target, c.general.tab_spaces)
                > c.general.max_width.min(c.comments.max_width)
            })
        {
            continue;
        }
        for (gap, col, _) in group
        {
            edits.gap(source, gap, " ".repeat(target - col), &protected);
        }
    }
    edit::apply_validated(source, edits.finish(), "trailing comments")
}
