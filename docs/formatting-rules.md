# Formatting rules

See the bundled configuration reference for every supported rule and default.
The native passes modify whitespace at syntax-owned anchors; numeric formatting
is separately validated. No pass reorders expressions, imports, fields or tokens.

Allman uses separate-line braces/else; KR attaches openings and else; Stroustrup
uses KR openings and a separate else. Selected nonempty containers expand direct
statements/fields onto separate lines. Preserve leaves brace layout untouched by
that pass, although an enabled Rustfmt preprocessor can still change baseline layout.

Alignment uses compatible consecutive sibling nodes, including original list
commas. Shorthand/update fields, self/unnamed/variadic parameters, implicit enum
variants and unsupported candidates split groups. Width/padding violations reject
all edits for a group. Multiline candidates require explicit opt-in.

Expressions wrap at binary operators, chain dots and list boundaries. Logical
condition terms retain comparisons; parentheses and evaluation order remain exact.
Unbreakable text may exceed max_width. Comment alignment only edits whitespace
before existing trailing comments. Integer normalization changes grouping/case,
retaining radix, ungrouped digits, leading zeros and suffix.

All output must pass syntax, token/protected-content validation and a fixed-point
check. Target options without an implementation are rejected explicitly.
