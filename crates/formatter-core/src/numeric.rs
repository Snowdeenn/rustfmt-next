//! Integer formatting with separate radix/digits/suffix validation.
use crate::{
    Error,
    edit::{self, Edit},
    support::frozen,
};
use formatter_config::{Config, HexCase};
use formatter_parser::{formatting_ranges, integer_parts, nodes, parse};
pub(crate) fn run(source: &str, c: &Config) -> Result<String, Error>
{
    if !c.numeric.enabled()
    {
        return Ok(source.into());
    }
    let tree      = parse(source)?;
    let protected = formatting_ranges(source, &tree);
    let mut edits = Vec::new();
    let n         = &c.numeric;
    for node in nodes(&tree)
    {
        if node.kind() != "integer_literal"
            || frozen(node, &protected)
        {
            continue;
        }
        let text = &source[node.byte_range()];
        let Some((prefix, original, suffix)) = integer_parts(text) else
        {
            continue;
        };
        let (group, size) = match prefix
        {
            "0x" => (n.hex_grouping, n.hex_group_size),
            "0b" => (n.binary_grouping, n.binary_group_size),
            ""   => (n.decimal_grouping, n.decimal_group_size),
            _    => continue,
        };
        let mut digits = if group
        {
            original.replace('_', "")
        }
        else
        {
            original.into()
        };
        if prefix == "0x"
        {
            digits = match n.hex_literal_case
            {
                HexCase::Upper    => digits.to_ascii_uppercase(),
                HexCase::Lower    => digits.to_ascii_lowercase(),
                HexCase::Preserve => digits,
            };
        }
        if group
        {
            let len = digits.len();
            digits = digits
                .chars()
                .enumerate()
                .fold(String::new(), |mut s, (i, ch)|
                {
                    if i > 0
                        && (len - i) % size == 0
                    {
                        s.push('_');
                    }
                    s.push(ch);
                    s
                });
        }
        let replacement = format!("{prefix}{digits}{suffix}");
        if replacement != text
        {
            edits.push(Edit
                {
                    range: node.byte_range(),
                    replacement,
                });
        }
    }
    let out = edit::apply(source, edits, &protected)?;
    crate::validate_numeric(source, &out)?;
    Ok(out)
}
