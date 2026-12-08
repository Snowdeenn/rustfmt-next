# Configuration reference

Configuration is discovered from each input file's parent directory upwards.
For stdin and --print-config, discovery starts in the working directory.
The nearest rustfmt-next.toml wins; files are not merged across directories.
--config-path selects an explicit file. --init creates that path or
./rustfmt-next.toml without overwriting existing files.

Presets are applied first, explicit TOML options second, and dedicated CLI
options last. --preset selects the base preset over general.preset; explicit
TOML settings still win over preset defaults. --print-config prints the resolved
configuration for the current directory.

| Option | Default | Meaning |
| --- | --- | --- |
| general.edition | "2024" | Only edition 2024 is supported. |
| general.max_width | 100 | Target width, 20–1000. Also caps alignment; Rustfmt does not enforce a hard limit. |
| general.tab_spaces | 4 | Indent/tab-stop width, 1–16; independent alignment uses it to measure existing tabs. |
| general.hard_tabs | false | Use tabs for indentation. |
| general.newline_style | "Preserve" | Unix, Windows or Preserve. Preserve uses CRLF if the input contains CRLF; mixed endings are normalized by Rustfmt. |
| general.preset | "default" | default, systems, gpuopen, compact or preserve. |
| backend.rustfmt | true | Use the optional external Rustfmt process. |
| backend.toolchain | "stable" | Rustup toolchain: stable, beta or nightly. Requires rustfmt for that toolchain. |
| backend.fallback | "Error" | Error or Preserve. Preserve keeps the backend input on execution failure, then alignment may still run; validation failures always fail. |

CLI overrides: --max-width N, --tab-spaces N, --hard-tabs true/false,
--backend-rustfmt true/false, --threads N and --edition 2024.
--stdin-filepath PATH selects configuration based on a virtual input path. All deserialization is typed; unknown sections,
unknown keys, invalid enum values and unsupported settings are errors.
With the backend disabled, max_width and tab_spaces configure native passes.
Newline conversion changes only unprotected whitespace; a raw string or protected
region may therefore retain its original line endings. hard_tabs=true converts
unprotected leading indentation to tab stops. false uses spaces for newly emitted
indentation and preserves existing indentation outside native layout passes.
No external formatter is required for native passes or preservation.

Available presets are default, systems, gpuopen, compact and preserve. systems
selects a systems-oriented Allman/alignment layout; gpuopen uses operator-start
alignment; compact selects KR and automatic layouts; preserve disables backend
and native rules unless explicit options enable them. Explicit TOML options
always override preset defaults.

Braces, functions, expressions, numeric, comments, performance and mandatory
safety options documented below are implemented. Unsupported target-schema
settings such as imports, blank_lines, argument-column alignment, comment reflow,
GNU/Whitesmiths braces and parenthesis removal are rejected explicitly.

Files containing macros, attributes or directives bypass Rustfmt automatically.
Native passes preserve macros, literals, comments and attribute text byte-for-byte.
They may format surrounding code. rustfmt::skip and unknown/procedural attributes
protect their complete following item. A small built-in allowlist (repr, cfg,
allow/warn/deny/forbid/expect, inline, cold, must_use, test, doc, non_exhaustive,
track_caller, no_std, no_main, recursion_limit, type_length_limit, crate_name,
crate_type) permits formatting while retaining the attribute bytes. Both outer
`#[...]` and inner `#![...]` forms are recognized. Unknown inner attributes and
inner `rustfmt::skip` protect their entire enclosing scope. Built-in attribute
names must match exactly; custom names and paths remain protected. `--check`
reports differences in the code eligible for formatting within these rules.
Derives containing only standard traits (Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash) permit formatting of their item; other derives and cfg_attr remain protected. Off/on directives
protect their interval, support nesting, and an unmatched off protects to EOF.

## Vertical alignment

| Option | Default | Meaning |
| --- | --- | --- |
| alignment.enabled | false | Enable independent vertical alignment after optional Rustfmt. The repository config enables it. |
| alignment.local_variables | true | Align initialized let declarations, including mut and single-line patterns. |
| alignment.local_variable_types | true | In fully typed local groups, align type starts after colons, then align equals signs. When false, leave colon-to-type whitespace intact and align only equals signs. |
| alignment.constants | true | Align initialized global, local and associated constants, including mixed visibility. Align both type starts and equals signs. |
| alignment.statics | true | Align initialized statics, including mut and mixed visibility, with type and equals alignment. Uninitialized extern statics are preserved. |
| alignment.assignments | true | Align standalone plain assignments on separate lines. |
| alignment.compound_assignments | true | Align +=, -=, *=, /=, %=, &=, |=, ^=, <<= and >>= with eligible plain assignments. |
| alignment.assignment_operator_anchor | "Equals" | Equals aligns the final '=' of assignment operators; Start aligns their first character. Whitespace never splits an operator. |
| alignment.function_parameters | true | Align types after colons in named function/method/trait/closure/function-pointer parameters. All self receivers, unnamed and variadic parameters are untouched and split groups. |
| alignment.struct_fields | true | Align types after colons for named struct, union and enum-variant fields. Tuple fields are preserved. |
| alignment.struct_initializers | true | Align explicit initializer values after colons. Shorthand fields and '..base' are preserved and split groups. |
| alignment.enum_discriminants | true | Align '=' on explicitly valued variants. Implicit variants split groups. |
| alignment.match_arms | true | Align '=>' after complete patterns and guards, including alternatives and destructuring. Multiline arms follow break_on_multiline. |
| alignment.binary_operators | false | With alignment enabled, use leading binary operators on multiline/over-width expressions unless an explicit operator position is set. |
| alignment.binary_operands | false | Align compatible inner binary operators across different lines of one expression, subject to group width/padding limits. |
| alignment.multiline_conditions | false | Lay out logical if/while conditions vertically when alignment is enabled. |
| alignment.trailing_comments | false | Enable trailing-comment alignment when alignment is enabled. |
| alignment.mixed_local_types | "Separate" | Separate splits typed/untyped local groups. Together aligns their equals signs together without changing colon-to-type whitespace. Fully typed groups still follow local_variable_types. |
| alignment.groups.consecutive_only | true | Only consecutive sibling candidates are supported; false is rejected. |
| alignment.groups.same_scope_only | true | Never cross syntax scopes; false is rejected. |
| alignment.groups.break_on_blank_line | true | A blank line splits a group. When false, whitespace-only blank lines may separate members. |
| alignment.groups.break_on_comment | true | Intervening comments split groups; false is rejected. Inline/trailing comments are never edited. |
| alignment.groups.break_on_attribute | true | Attribute boundaries cannot be crossed; false is rejected. Built-in attribute text is opaque; skip/custom attributes freeze their item. |
| alignment.groups.break_on_multiline | true | Skip multiline candidates and split groups. When false, multiline values/types/arms may join groups if the header through their alignment anchor is on one line. Only header spacing changes. |
| alignment.groups.max_padding | 32 | Maximum extra spaces per candidate relative to one space in each edited gap, summed across type and equals alignment; allowed 0–256. |
| alignment.groups.respect_max_width | true | Reject the entire group's edits if any resulting header line, including trailing comments, exceeds general.max_width. Untouched continuation lines are not wrapped. |
| alignment.groups.minimum_group_size | 2 | Minimum consecutive compatible candidates, allowed 2–1024. Singletons are never normalized. |

Only candidates on their own lines are aligned; no lists are wrapped. Local
variables, constants and statics need initializers. Multiline headers through an
anchor, or comments inside the gaps to be edited, cause the candidate to be
skipped and the group split. Categories are grouped independently, except plain
and compound assignments can share a group. Within an assignment chain, only
the first assignment operator in source order is aligned.

Existing pattern/type/literal text and indentation are preserved. Only ASCII
spaces/tabs in the gaps before operators/equals/arrows or after colons can be
replaced. Commas remain byte-for-byte unchanged; list separators outside named
nodes are accounted for when grouping. All self receiver spellings, including
typed self, are preserved. Comments, attributes and syntax scopes are boundaries.
The pass uses Unicode display widths and configured tab stops, with spaces for
padding; actual display width can still depend on the editor's font/rendering.
It does not normalize whitespace after '=' or '=>', and does not format inside
patterns, expressions or types. Width and padding limits are computed from the
candidate layout, not existing alignment, to keep decisions stable across
repeated passes. If a limit fails, existing group text is retained.

With Rustfmt preprocessing, a short list may collapse onto a single line and
therefore cease to be an alignment candidate. Use independent alignment to keep
existing layout, or configure Rustfmt's available width settings. To force a multiline list, use
functions.parameters_layout or functions.arguments_layout = "Tall". The current Tree-sitter grammar rejects
closure parameters with a final comma even though Rust accepts them; the CLI
returns parse-error code 3 and preserves the original file.

## Braces

braces.default defaults to Preserve. Each following optional key overrides the
default for its construction: functions, methods, structures, unions,
enumerations, implementations, traits, modules, extern_blocks, if_expressions,
else_expressions, for_loops, while_loops, loop_expressions, match_expressions,
match_arm_blocks, struct_literals, unsafe_blocks, async_blocks, const_blocks,
closures, anonymous_blocks. Methods inherit functions before default if unset.

Supported values: Allman, KR, Stroustrup and Preserve. Allman puts braces and
else on separate lines; KR uses same-line openings and '} else {'; Stroustrup
uses KR openings and a separate else line. Nonempty selected containers expand
their direct statements/fields onto separate lines with structural indentation.
Empty Allman blocks expand; empty KR/Stroustrup blocks use '{}'. Preserve leaves
that construction's brace placement to the input/backend. GNU/Whitesmiths are
recognized but explicitly rejected because their indentation is not implemented.
Comments and protected regions are never joined into code lines.

## Layout modes: Preserve, Auto, Tall and Vertical

Only the following four options accept these layout values. Values are quoted
TOML strings and case-sensitive. All four options default to "Preserve" before
preset/file overrides; use --print-config to inspect the effective settings.

| Option | Preserve | Auto | Tall | Vertical |
| --- | --- | --- | --- | --- |
| functions.parameters_layout | Keep parameter-list line breaks. | Compact parameters onto one line when the header fits max_width; otherwise put parameters on separate lines. | Force parameters onto separate lines. | Alias of Tall. |
| functions.arguments_layout | Keep call-argument line breaks; repair existing multiline indentation when brace layout is active. | Compact fitting calls; expand calls whose arguments/width require multiple lines. | Force arguments onto separate lines. | Alias of Tall. |
| expressions.condition_layout | No explicit condition-layout rule. | Join a simple if/while binary condition when the line fits max_width; put logical terms separated by && or &#124;&#124; on separate lines, even when short. | Force logical condition terms onto separate lines, even when short. | Alias of Tall. |
| expressions.chain_layout | Keep chain-dot placement in this pass. | Wrap existing multiline/over-width field, method and await chains. A fitting receiver.method head stays together even with multiline arguments. | Force chain dots to lead separate lines. | Alias of Tall. |

Auto is context-specific: lists can be collapsed, while chain Auto is not a
universal "join all existing lines" rule. Comments inside a gap, protected code,
multiline elements and unbreakable text can prevent compaction or wrapping.
No mode guarantees every line is at most max_width.

Preserve describes the corresponding native pass, not the entire pipeline.
Rustfmt preprocessing or other enabled rules can still change baseline layout.
For conditions, alignment.multiline_conditions=true can request vertical layout
and alignment.binary_operators=true can activate operator layout independently.
Use --print-config to check those flags when a preset appears to override a
Preserve setting.

### Parameters versus arguments versus column alignment

Parameters are declarations such as `width: u32` in `fn create(width: u32)`.
Arguments are expressions such as `1920` in `create(1920)`.
The functions.*_layout options choose line breaks; alignment.function_parameters
controls extra spaces between parameter names/colons and types. They are separate.
Turning column alignment off does not turn a Tall list into an inline list.

For adaptive lists without parameter columns:

```toml
[functions]
parameters_layout = "Auto"
arguments_layout = "Auto"

[alignment]
function_parameters = false
```

A short parameter list may become `fn draw(x: u32, y: u32,)` in native-only mode;
with Tall it stays on separate lines. Native layout retains original commas.
The backend may normalize optional final commas in the explicitly permitted
contexts. Comments and self receiver tokens remain protected.

For one parameter/argument per line:

```toml
[functions]
parameters_layout = "Tall"
arguments_layout = "Tall"
```

For vertical conditions and chains with leading binary operators:

```toml
[expressions]
condition_layout = "Vertical"
chain_layout = "Vertical"
binary_operator_position = "Leading"
binary_operator_indent = "Fixed"
if_spacing = 1
```

### Other choice-valued options do not accept Auto

| Option | Accepted values | Meaning |
| --- | --- | --- |
| expressions.binary_operator_position | Preserve, Leading, Trailing | Keep operator placement, place it before a continuation operand, or place it at the preceding line's end. |
| expressions.binary_operator_indent | Aligned, Fixed | Continuations align to expression start, or use one indent beyond the line base. Conditions use one indent beyond their base. |
| alignment.assignment_operator_anchor | Start, Equals | Align the first operator character, or its final equals sign. |
| alignment.mixed_local_types | Separate, Together | Split typed/untyped local groups, or align their equals signs together. |
| numeric.hex_literal_case | Preserve, Upper, Lower | Retain digit case or normalize it. |
| general.newline_style | Preserve, Unix, Windows | Retain/detect line endings, or request LF/CRLF outside protected bytes. |
| backend.fallback | Error, Preserve | Fail a backend execution error, or retain its input before native passes. Validation failures still fail. |

All brace options accept Allman, KR, Stroustrup and Preserve as described above;
GNU and Whitesmiths are recognized but unsupported. Boolean switches such as
alignment.function_parameters accept only true/false, never "Auto".

## Expressions and list option reference



| Option | Default | Meaning |
| --- | --- | --- |
| expressions.binary_operator_position | Preserve | Preserve, Leading or Trailing. Repositions operators in multiline/over-width expressions without changing token order or parentheses. |
| expressions.binary_operator_indent | Aligned | Aligned uses the expression start column; Fixed uses one indent beyond the line base. Conditions use one indent beyond their base. |
| expressions.condition_layout | Preserve | Preserve, Auto, Vertical or Tall. Auto joins fitting simple conditions (including existing multiline comparisons) and splits logical chains at &&/&#124;&#124;, even when short. This applies even when alignment.multiline_conditions=true. Long conditions wrap; comments and multiline operands can prevent joining. Vertical/Tall force multiline conditions. Comparisons inside logical terms stay together. |
| expressions.chain_layout | Preserve | Preserve, Auto, Vertical or Tall. Auto wraps multiline/over-width field/method/await chains; Vertical/Tall force dot-leading chains. |
| expressions.if_spacing | unset | When provided, set 1–4 spaces between 'if' and its condition. An unset value preserves the existing gap. |
| expressions.preserve_parentheses | true | Mandatory; false is rejected. |
| functions.parameters_layout | Preserve | Preserve, Auto, Tall or Vertical; wrap existing named/unnamed parameter lists with their original commas. |
| functions.arguments_layout | Preserve | Same modes for call arguments; no argument reordering or comma insertion. |

Tall/Vertical force existing lists onto separate lines. Auto compacts lists that fit max_width, including existing multiline lists; otherwise it wraps them. Commented or multiline elements prevent compaction. These are safe break opportunities,
not an optimal-width solver: unbreakable tokens, opaque text and long operands
can exceed max_width. Gaps containing comments are conservatively retained.

## Numeric literals

Only integer_literal nodes are normalized. Floating point and octal literals
are preserved. Radix, digit sequence (including leading zeros), numeric value
and type suffix are checked independently; grouping/case are the only exceptions
to strict token equality. Opaque macros, strings and skipped regions stay exact.
A separator underscore immediately before a suffix may be normalized with the
other separators, while the suffix itself stays unchanged.

| Option | Default | Meaning |
| --- | --- | --- |
| numeric.hex_literal_case | Preserve | Upper, Lower or Preserve hexadecimal digits. |
| numeric.hex_grouping | false | Group hexadecimal digits from the right. |
| numeric.hex_group_size | 4 | Group size, 1–32. |
| numeric.binary_grouping | false | Group binary digits from the right. |
| numeric.binary_group_size | 4 | Group size, 1–32. |
| numeric.decimal_grouping | false | Group decimal integer digits from the right. |
| numeric.decimal_group_size | 3 | Group size, 1–32. |
| numeric.preserve_suffixes | true | Mandatory; false is rejected. |

## Comments

comments.align_trailing=false by default; true aligns existing trailing line
comments in consecutive lines with the same syntax parent. Only the gap before
'//' changes. comments.max_width=100 caps the resulting line along with
max_width and the alignment padding limits. Comment contents and standalone/doc
comments remain byte-exact. comments.wrap=false, format_doc_code=false,
preserve_documentation=true and preserve_ascii_art=true are the supported values;
other values are rejected. max_width accepts 20–1000.

## Performance and safety

performance.parallel=true processes independent files concurrently.
performance.threads=0 selects up to eight available CPUs; 1–256 select an explicit
worker count. parallel=false serializes the affected files. Settings from each
file's nearest config are honored; diagnostics/diffs remain in sorted path order.

All of these safety options default to true and cannot be disabled:
preserve_macros, preserve_strings, preserve_comments, preserve_attributes,
validate_syntax, validate_tokens, validate_idempotence, reject_invalid_input,
fail_on_validation_error. Syntax, tokens and protected bytes are validated after
each changing pass. The Rustfmt backend alone may add/remove optional final commas in use-lists, call arguments, function parameters, array expressions and named struct initializers/patterns;
other commas (including single-element tuples/types) stay significant. Numeric changes
use their dedicated validator. The complete
pipeline must reach an identical fixed point within four iterations; cycles or
failure to stabilize are errors and no file is written.

List indentation is computed from enclosing syntax containers and lists, so
nested closures/calls do not depend on indentation left by a previous pass.
For line comments, the CR in a CRLF terminator is part of the newline delimiter,
not the protected comment payload. Real comment text and embedded literal line
endings remain protected; newline edits never create a second CR.

When function_parameters=false and parameter layout is active, existing name/type
column padding is normalized to a single space after the colon. This does not
change the self receiver or comments. Auto layout retains significant original
commas, so native-only compaction can keep a final comma on the single line.

Blocks inside call arguments inherit the list's continuation depth: an Allman
struct-literal brace aligns with its argument, fields are one indent deeper, and
the closing parenthesis aligns with the call. Preserve argument layout retains
line breaks while correcting indentation in multiline calls with active brace
layout. Auto does not split a fitting receiver.method head solely because its
argument list is multiline; Vertical/Tall chain layout can still force dot breaks.
