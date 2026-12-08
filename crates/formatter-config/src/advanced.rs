//! Layout and production settings. Unsupported settings are rejected, never ignored.
use crate::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BraceStyle {
    Allman,
    KR,
    Stroustrup,
    GNU,
    Whitesmiths,
    #[default]
    Preserve,
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Braces {
    pub default: BraceStyle,
    pub functions: Option<BraceStyle>,
    pub methods: Option<BraceStyle>,
    pub structures: Option<BraceStyle>,
    pub unions: Option<BraceStyle>,
    pub enumerations: Option<BraceStyle>,
    pub implementations: Option<BraceStyle>,
    pub traits: Option<BraceStyle>,
    pub modules: Option<BraceStyle>,
    pub extern_blocks: Option<BraceStyle>,
    pub if_expressions: Option<BraceStyle>,
    pub else_expressions: Option<BraceStyle>,
    pub for_loops: Option<BraceStyle>,
    pub while_loops: Option<BraceStyle>,
    pub loop_expressions: Option<BraceStyle>,
    pub match_expressions: Option<BraceStyle>,
    pub match_arm_blocks: Option<BraceStyle>,
    pub struct_literals: Option<BraceStyle>,
    pub unsafe_blocks: Option<BraceStyle>,
    pub async_blocks: Option<BraceStyle>,
    pub const_blocks: Option<BraceStyle>,
    pub closures: Option<BraceStyle>,
    pub anonymous_blocks: Option<BraceStyle>,
}
impl Braces
{
    pub fn validate(&self) -> Result<(), Error>
    {
        let values = [
            self.default,
            self.functions.unwrap_or(self.default),
            self.methods.unwrap_or(self.default),
            self.structures.unwrap_or(self.default),
            self.unions.unwrap_or(self.default),
            self.enumerations.unwrap_or(self.default),
            self.implementations.unwrap_or(self.default),
            self.traits.unwrap_or(self.default),
            self.modules.unwrap_or(self.default),
            self.extern_blocks.unwrap_or(self.default),
            self.if_expressions.unwrap_or(self.default),
            self.else_expressions.unwrap_or(self.default),
            self.for_loops.unwrap_or(self.default),
            self.while_loops.unwrap_or(self.default),
            self.loop_expressions.unwrap_or(self.default),
            self.match_expressions.unwrap_or(self.default),
            self.match_arm_blocks.unwrap_or(self.default),
            self.struct_literals.unwrap_or(self.default),
            self.unsafe_blocks.unwrap_or(self.default),
            self.async_blocks.unwrap_or(self.default),
            self.const_blocks.unwrap_or(self.default),
            self.closures.unwrap_or(self.default),
            self.anonymous_blocks.unwrap_or(self.default),
        ];
        if values
            .iter()
            .any(|v| matches!(v, BraceStyle::GNU | BraceStyle::Whitesmiths))
        {
            return Err(Error::Invalid("GNU and Whitesmiths brace indentation are not supported; use Allman, KR, Stroustrup or Preserve"
                .into()));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Layout {
    #[default]
    Preserve,
    Auto,
    Tall,
    Vertical,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OperatorPosition {
    #[default]
    Preserve,
    Leading,
    Trailing,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OperatorIndent {
    #[default]
    Aligned,
    Fixed,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Expressions {
    pub binary_operator_position: OperatorPosition,
    pub binary_operator_indent: OperatorIndent,
    pub condition_layout: Layout,
    pub chain_layout: Layout,
    pub if_spacing: Option<usize>,
    pub preserve_parentheses: bool,
}
impl Default for Expressions
{
    fn default() -> Self
    {
        Self
        {
            binary_operator_position: OperatorPosition::Preserve,
            binary_operator_indent:   OperatorIndent::Aligned,
            condition_layout:         Layout::Preserve,
            chain_layout:             Layout::Preserve,
            if_spacing:               None,
            preserve_parentheses:     true,
        }
    }
}
impl Expressions
{
    pub fn validate(&self) -> Result<(), Error>
    {
        if self
            .if_spacing
            .is_some_and(|s| !(1..=4).contains(&s))
            || !self.preserve_parentheses
        {
            return Err(Error::Invalid(
                    "expressions.if_spacing must be 1–4 and preserve_parentheses must be true".into(),
                ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Functions {
    pub parameters_layout: Layout,
    pub arguments_layout: Layout,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HexCase {
    Upper,
    Lower,
    #[default]
    Preserve,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Numeric {
    pub hex_literal_case: HexCase,
    pub hex_grouping: bool,
    pub hex_group_size: usize,
    pub binary_grouping: bool,
    pub binary_group_size: usize,
    pub decimal_grouping: bool,
    pub decimal_group_size: usize,
    pub preserve_suffixes: bool,
}
impl Default for Numeric
{
    fn default() -> Self
    {
        Self
        {
            hex_literal_case:   HexCase::Preserve,
            hex_grouping:       false,
            hex_group_size:     4,
            binary_grouping:    false,
            binary_group_size:  4,
            decimal_grouping:   false,
            decimal_group_size: 3,
            preserve_suffixes:  true,
        }
    }
}
impl Numeric
{
    pub fn enabled(&self) -> bool
    {
        self.hex_literal_case
        != HexCase::Preserve
        || self.hex_grouping
        || self.binary_grouping
        || self.decimal_grouping
    }
    pub fn validate(&self) -> Result<(), Error>
    {
        if !self.preserve_suffixes
            || [
                self.hex_group_size,
                self.binary_group_size,
                self.decimal_group_size,
            ]
                .iter()
                .any(|s| !(1..=32).contains(s))
        {
            return Err(Error::Invalid(
                    "numeric group sizes must be 1–32 and preserve_suffixes must be true".into(),
                ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Comments {
    pub wrap: bool,
    pub max_width: usize,
    pub align_trailing: bool,
    pub preserve_documentation: bool,
    pub format_doc_code: bool,
    pub preserve_ascii_art: bool,
}
impl Default for Comments
{
    fn default() -> Self
    {
        Self
        {
            wrap:                   false,
            max_width:              100,
            align_trailing:         false,
            preserve_documentation: true,
            format_doc_code:        false,
            preserve_ascii_art:     true,
        }
    }
}
impl Comments
{
    pub fn validate(&self) -> Result<(), Error>
    {
        if self.wrap
            || self.format_doc_code
            || !self.preserve_documentation
            || !self.preserve_ascii_art
            || !(20..=1000).contains(&self.max_width)
        {
            return Err(Error::Invalid("comment rewriting is unsupported; keep wrap/format_doc_code=false, preserve_documentation/preserve_ascii_art=true, max_width=20–1000"
                .into()));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Performance {
    pub parallel: bool,
    pub threads: usize,
}
impl Default for Performance
{
    fn default() -> Self
    {
        Self
        {
            parallel: true,
            threads:  0,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Safety {
    pub preserve_macros: bool,
    pub preserve_strings: bool,
    pub preserve_comments: bool,
    pub preserve_attributes: bool,
    pub validate_syntax: bool,
    pub validate_tokens: bool,
    pub validate_idempotence: bool,
    pub reject_invalid_input: bool,
    pub fail_on_validation_error: bool,
}
impl Default for Safety
{
    fn default() -> Self
    {
        Self
        {
            preserve_macros:          true,
            preserve_strings:         true,
            preserve_comments:        true,
            preserve_attributes:      true,
            validate_syntax:          true,
            validate_tokens:          true,
            validate_idempotence:     true,
            reject_invalid_input:     true,
            fail_on_validation_error: true,
        }
    }
}
impl Safety
{
    pub fn validate(&self) -> Result<(), Error>
    {
        if ![
            self.preserve_macros,
            self.preserve_strings,
            self.preserve_comments,
            self.preserve_attributes,
            self.validate_syntax,
            self.validate_tokens,
            self.validate_idempotence,
            self.reject_invalid_input,
            self.fail_on_validation_error,
        ]
            .iter()
            .all(|v| *v)
        {
            return Err(Error::Invalid(
                    "all safety settings are mandatory and must remain true".into(),
                ));
        }
        Ok(())
    }
}
