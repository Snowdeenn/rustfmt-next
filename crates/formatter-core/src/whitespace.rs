//! Explicit newline conversion and hard-tab indentation outside protected bytes.
use crate::{Error, edit, support::*};
use formatter_config::{Config, NewlineStyle};
use formatter_parser::{formatting_ranges, parse};
pub(crate) fn run(source: &str, c: &Config) -> Result<String, Error>
{
    if !c.general.hard_tabs
        && c.general.newline_style == NewlineStyle::Preserve
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    let mut edits = Edits::default();
    if c.general.newline_style != NewlineStyle::Preserve
    {
        for (i, _) in source.match_indices('\n')
        {
            let start = if i > 0
                && source.as_bytes()[i - 1] == b'\r'
            {
                i - 1
            }
            else
            {
                i
            };
            edits.gap(source, start..i + 1, newline(source, c).into(), &protected);
        }
    }
    if c.general.hard_tabs
    {
        let mut start = 0;
        for line in source.split_inclusive('\n')
        {
            let prefix = line.find(|ch| ch != ' ' && ch != '\t').unwrap_or(line.len());
            if prefix > 0
            {
                let col = width(&line[..prefix], 0, c.general.tab_spaces);
                edits.gap(source, start..start + prefix, indent(col, c), &protected);
            }
            start += line.len();
        }
    }
    edit::apply_validated(source, edits.finish(), "explicit whitespace normalization")
}
