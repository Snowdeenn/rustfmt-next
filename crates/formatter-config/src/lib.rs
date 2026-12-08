//! Strict, typed configuration and ancestor discovery.
mod advanced;
pub use advanced::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

/// Bundled CLI configuration reference.
pub const REFERENCE: &str = include_str!("../configuration.md");

pub const FILE_NAME: &str = "rustfmt-next.toml";

#[derive(Debug, Error)]
pub enum Error {
    #[error("configuration I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid or unsupported configuration: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("configuration: {0}")]
    Invalid(String),
    #[error("configuration serialization: {0}")]
    Serialize(#[from] toml::ser::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub general: General,
    pub backend: Backend,
    pub alignment: Alignment,
    pub braces: Braces,
    pub expressions: Expressions,
    pub functions: Functions,
    pub numeric: Numeric,
    pub comments: Comments,
    pub performance: Performance,
    pub safety: Safety,
}

/// Only implemented alignment categories are accepted.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Alignment {
    pub enabled: bool,
    pub local_variables: bool,
    pub local_variable_types: bool,
    pub constants: bool,
    pub statics: bool,
    pub assignments: bool,
    pub compound_assignments: bool,
    pub assignment_operator_anchor: AssignmentOperatorAnchor,
    pub function_parameters: bool,
    pub struct_fields: bool,
    pub struct_initializers: bool,
    pub enum_discriminants: bool,
    pub match_arms: bool,
    pub binary_operators: bool,
    pub binary_operands: bool,
    pub multiline_conditions: bool,
    pub trailing_comments: bool,
    pub mixed_local_types: MixedLocalTypes,
    pub groups: AlignmentGroups,
}
impl Default for Alignment
{
    fn default() -> Self
    {
        Self
        {
            enabled:                    false,
            local_variables:            true,
            local_variable_types:       true,
            constants:                  true,
            statics:                    true,
            assignments:                true,
            compound_assignments:       true,
            assignment_operator_anchor: AssignmentOperatorAnchor::Equals,
            function_parameters:        true,
            struct_fields:              true,
            struct_initializers:        true,
            enum_discriminants:         true,
            match_arms:                 true,
            binary_operators:           false,
            binary_operands:            false,
            multiline_conditions:       false,
            trailing_comments:          false,
            mixed_local_types:          MixedLocalTypes::Separate,
            groups:                     AlignmentGroups::default(),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssignmentOperatorAnchor {
    Start,
    Equals,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MixedLocalTypes {
    Separate,
    Together,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AlignmentGroups {
    pub consecutive_only: bool,
    pub same_scope_only: bool,
    pub break_on_blank_line: bool,
    pub break_on_comment: bool,
    pub break_on_attribute: bool,
    pub break_on_multiline: bool,
    pub max_padding: usize,
    pub respect_max_width: bool,
    pub minimum_group_size: usize,
}
impl Default for AlignmentGroups
{
    fn default() -> Self
    {
        Self
        {
            consecutive_only:    true,
            same_scope_only:     true,
            break_on_blank_line: true,
            break_on_comment:    true,
            break_on_attribute:  true,
            break_on_multiline:  true,
            max_padding:         32,
            respect_max_width:   true,
            minimum_group_size:  2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct General {
    pub edition: String,
    pub max_width: usize,
    pub tab_spaces: usize,
    pub hard_tabs: bool,
    pub newline_style: NewlineStyle,
    pub preset: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum NewlineStyle {
    Unix,
    Windows,
    Preserve,
}

impl Default for General
{
    fn default() -> Self
    {
        Self
        {
            edition:       "2024".into(),
            max_width:     100,
            tab_spaces:    4,
            hard_tabs:     false,
            newline_style: NewlineStyle::Preserve,
            preset:        "default".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Backend {
    pub rustfmt: bool,
    pub toolchain: String,
    pub fallback: Fallback,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Fallback {
    Error,
    Preserve,
}
impl Default for Backend
{
    fn default() -> Self
    {
        Self
        {
            rustfmt:   true,
            toolchain: "stable".into(),
            fallback:  Fallback::Error,
        }
    }
}

impl Config
{
    pub fn preset(name: &str) -> Result<Self, Error>
    {
        let mut config = Self::default();
        match name
        {
            "default" =>
            {
            }
            "preserve" => config.backend.rustfmt = false,
            "systems" | "gpuopen" =>
            {
                config.general.max_width                    = 120;
                config.alignment.enabled                    = true;
                config.alignment.binary_operators           = true;
                config.alignment.binary_operands            = true;
                config.alignment.multiline_conditions       = true;
                config.alignment.trailing_comments          = true;
                config.braces.default                       = BraceStyle::Allman;
                config.expressions.binary_operator_position = OperatorPosition::Leading;
                config.expressions.condition_layout         = Layout::Vertical;
                config.expressions.if_spacing               = Some(2);
                config.expressions.chain_layout             = Layout::Auto;
                config.numeric.hex_literal_case             = HexCase::Upper;
                config.numeric.hex_grouping                 = true;
                config.numeric.binary_grouping              = true;
                config.functions.parameters_layout          = Layout::Tall;
                if name == "gpuopen"
                {
                    config.alignment.assignment_operator_anchor = AssignmentOperatorAnchor::Start;
                }
            }
            "compact" =>
            {
                config.braces.default              = BraceStyle::KR;
                config.expressions.chain_layout    = Layout::Auto;
                config.functions.arguments_layout  = Layout::Auto;
                config.functions.parameters_layout = Layout::Auto;
            }
            _ =>
            {
                return Err(Error::Invalid(format!(
                    "unknown preset `{name}`; use default, systems, gpuopen, compact or preserve"
                )));
            }
        }
        config.general.preset = name.into();
        Ok(config)
    }

    /// Select a preset first, then overlay explicit TOML values.

    /// A CLI preset overrides the preset name but not explicit file options.

    pub fn from_toml(source: &str, cli_preset: Option<&str>) -> Result<Self, Error>
    {
        Self::from_toml_with_overrides(source, cli_preset, |_|
            {
            })
    }

    /// Apply command-line overrides before validating the resolved configuration.

    pub fn from_toml_with_overrides(
        source: &str,
        cli_preset: Option<&str>,
        overrides: impl FnOnce(&mut Self),
    ) -> Result<Self, Error>
    {
        let raw: toml::Value = toml::from_str(source)?;
        let file_preset = raw
            .get("general")
            .and_then(|g| g.get("preset"))
            .and_then(|p| p.as_str());
        let name     = cli_preset.or(file_preset).unwrap_or("default").to_owned();
        let mut base = toml::Value::try_from(Self::preset(&name)?)?;
        merge(&mut base, raw);
        let mut config: Self = base.try_into()?;
        config.general.preset = name;
        overrides(&mut config);
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), Error>
    {
        Self::preset(&self.general.preset)?;
        if self.general.edition != "2024"
        {
            return Err(Error::Invalid("only edition 2024 is supported".into()));
        }
        if !(20..=1000).contains(&self.general.max_width)
        {
            return Err(Error::Invalid(
                    "general.max_width must be between 20 and 1000".into(),
                ));
        }
        if !(1..=16).contains(&self.general.tab_spaces)
        {
            return Err(Error::Invalid(
                    "general.tab_spaces must be between 1 and 16".into(),
                ));
        }
        if !matches!(
            self.backend.toolchain.as_str(),
            "stable" | "beta" | "nightly"
        )
        {
            return Err(Error::Invalid(
                    "backend.toolchain must be stable, beta or nightly".into(),
                ));
        }
        let groups = &self.alignment.groups;
        if !groups.consecutive_only
            || !groups.same_scope_only
            || !groups.break_on_comment
            || !groups.break_on_attribute
        {
            return Err(Error::Invalid("alignment groups require consecutive_only, same_scope_only, break_on_comment and break_on_attribute = true; relaxed boundaries are not supported"
                .into()));
        }
        if !(2..=1024).contains(&groups.minimum_group_size)
            || groups.max_padding > 256
        {
            return Err(Error::Invalid(
                    "alignment.groups.minimum_group_size must be 2–1024 and max_padding must be 0–256".into(),
                ));
        }
        self.braces.validate()?;
        self.expressions.validate()?;
        self.numeric.validate()?;
        self.comments.validate()?;
        self.safety.validate()?;
        if self.performance.threads > 256
        {
            return Err(Error::Invalid("performance.threads must be 0–256".into()));
        }
        Ok(())
    }

    pub fn to_toml(&self) -> Result<String, Error>
    {
        Ok(toml::to_string_pretty(self)?)
    }
}
fn merge(base: &mut toml::Value, overlay: toml::Value)
{
    if let (Some(a), Some(b)) = (base.as_table_mut(), overlay.as_table())
    {
        for (k, v) in b
        {
            if let Some(old) = a.get_mut(k)
            {
                merge(old, v.clone());
            }
            else
            {
                a.insert(k.clone(), v.clone());
            }
        }
    }
    else
    {
        *base = overlay;
    }
}

/// The nearest ancestor configuration wins. Read errors are never hidden.
pub fn discover(start: &Path) -> Result<Option<PathBuf>, Error>
{
    for directory in start.ancestors()
    {
        let path = directory.join(FILE_NAME);
        match fs::metadata(&path)
        {
            Ok(m) if m.is_file() => return Ok(Some(path)),
            Ok(_) =>
            {
                return Err(Error::Invalid(format!(
                    "{} is not a regular file",
                    path.display()
                )));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound =>
            {
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests
{
    use super::*;
    #[test]
    fn strict_options()
    {
        for input in [
            "[alignment]\nnot_an_option=true",
            "[general]\nmax_wdth=80",
            "[general]\nmax_width=0",
            "[general]\nedition='2021'",
            "[backend]\nfallback='Ignore'",
        ]
        {
            assert!(Config::from_toml(input, None).is_err(), "{input}");
        }
    }
    #[test]
    fn presets_and_roundtrip()
    {
        let c = Config::from_toml(
            "[general]\npreset='preserve'\n[backend]\nrustfmt=true",
            None,
        )
            .unwrap();
        assert!(c.backend.rustfmt);
        assert_eq!(
            Config::from_toml(&c.to_toml().unwrap(), None)
                .unwrap()
                .general
                .preset,
            "preserve"
        );
        assert!(
            !Config::from_toml("", Some("preserve"))
                .unwrap()
                .backend
                .rustfmt
        );
        assert_eq!(
            Config::preset("systems").unwrap().braces.default,
            BraceStyle::Allman
        );
    }
}

#[cfg(test)]
mod alignment_tests
{
    use super::*;
    #[test]
    fn supported_and_unsupported_group_settings()
    {
        let c = Config::from_toml("[alignment]\nenabled=true\nmixed_local_types='Together'\n[alignment.groups]\nbreak_on_multiline=false\nbreak_on_blank_line=false\nmax_padding=0\n",None)
            .unwrap();
        assert_eq!(c.alignment.mixed_local_types, MixedLocalTypes::Together);
        assert_eq!(
            Config::from_toml(&c.to_toml().unwrap(), None)
                .unwrap()
                .alignment
                .groups
                .max_padding,
            0
        );
        for input in [
            "[alignment]\nfunction_arguments=true",
            "[alignment]\nmixed_local_types='Guess'",
            "[alignment.groups]\nminimum_group_size=1",
            "[alignment.groups]\nmax_padding=257",
            "[alignment.groups]\nsame_scope_only=false",
            "[alignment.groups]\nconsecutive_only=false",
            "[alignment.groups]\nbreak_on_comment=false",
            "[alignment.groups]\nbreak_on_attribute=false",
        ]
        {
            assert!(Config::from_toml(input, None).is_err(), "{input}");
        }
    }
}

#[cfg(test)]
mod phase2_tests
{
    use super::*;
    #[test]
    fn complete_phase2_options_roundtrip()
    {
        let input = "[alignment]\nenabled=true\nstatics=false\nassignments=false\ncompound_assignments=false\nassignment_operator_anchor='Start'\nfunction_parameters=false\nstruct_fields=false\nstruct_initializers=false\nenum_discriminants=false\nmatch_arms=false\n";
        let c = Config::from_toml(input, None).unwrap();
        let roundtrip = Config::from_toml(&c.to_toml().unwrap(), None).unwrap();
        let a = &roundtrip.alignment;
        assert_eq!(
            a.assignment_operator_anchor,
            AssignmentOperatorAnchor::Start
        );
        assert!(
            !a.statics
                && !a.assignments
                && !a.compound_assignments
                && !a.function_parameters
                && !a.struct_fields
                && !a.struct_initializers
                && !a.enum_discriminants
                && !a.match_arms
        );
        for input in [
            "[alignment]\nassignment_operator_anchor='End'",
            "[alignment]\nstatics='true'",
            "[alignment]\nmatch_arms=1",
            "[alignment]\nnot_an_option=true",
        ]
        {
            assert!(Config::from_toml(input, None).is_err(), "{input}");
        }
    }
}
