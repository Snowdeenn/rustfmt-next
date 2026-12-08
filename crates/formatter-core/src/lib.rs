//! Safe formatting orchestration and validated byte edits.
mod alignment;
mod braces;
mod comments;
pub mod edit;
mod expressions;
mod numeric;
pub mod rustfmt;
mod support;
mod whitespace;
use formatter_config::Config;
use formatter_parser::{fingerprint, parse, requires_preservation};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] formatter_config::Error),
    #[error(transparent)]
    Syntax(#[from] formatter_parser::Error),
    #[error("validation failed after {pass}: {message}")]
    Validation { pass: &'static str, message: String },
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
}

/// Validate a transformation without claiming semantic equivalence.
pub fn validate(before: &str, after: &str, pass: &'static str) -> Result<(), Error>
{
    validate_impl(before, after, pass, FingerprintMode::Strict)
}
fn validate_numeric(before: &str, after: &str) -> Result<(), Error>
{
    validate_impl(before, after, "numeric literals", FingerprintMode::Numeric)
}
/// Validate backend output, allowing optional trailing commas only in explicit safe list contexts.
pub fn validate_rustfmt(before: &str, after: &str) -> Result<(), Error>
{
    validate_impl(before, after, "rustfmt", FingerprintMode::Rustfmt)
}

#[derive(Clone, Copy)]
enum FingerprintMode
{
    Strict,
    Numeric,
    Rustfmt,
}

fn validate_impl(before: &str, after: &str, pass: &'static str, mode: FingerprintMode,) -> Result<(), Error>
{
    let before_tree = parse(before)?;
    let after_tree = parse(after)
        .map_err(|e| Error::Validation
        {
            pass,
            message: e.to_string(),
        })?;
    let protected_before = formatter_parser::formatting_ranges(before, &before_tree);
    let protected_after  = formatter_parser::formatting_ranges(after, &after_tree);
    let contents_before: Vec<_> = protected_before
        .iter()
        .map(|r| &before[r.clone()])
        .collect();
    let contents_after: Vec<_> = protected_after
        .iter()
        .map(|r| &after[r.clone()])
        .collect();
    let make_fingerprint = |text: &str, tree: &_| match mode
    {
        FingerprintMode::Numeric => formatter_parser::numeric_fingerprint(text, tree),
        FingerprintMode::Rustfmt => formatter_parser::rustfmt_fingerprint(text, tree),
        FingerprintMode::Strict  => fingerprint(text, tree),
    };
    let expected = make_fingerprint(before, &before_tree);
    let actual   = make_fingerprint(after, &after_tree);
    let mismatch = expected
        .iter()
        .zip(&actual)
        .position(|(a, b)| a != b)
        .or_else(|| (expected.len() != actual.len()).then_some(expected.len().min(actual.len())));
    if let Some(index) = mismatch
    {
        let backend = matches!(mode, FingerprintMode::Rustfmt);
        let input = formatter_parser::token_ranges(&before_tree, backend)
            .get(index)
            .map_or(before.len(), |r| r.start);
        let output = formatter_parser::token_ranges(&after_tree, backend)
            .get(index)
            .map_or(after.len(), |r| r.start);
        return Err(Error::Validation
            {
                pass,
                message: format!(
                "input {} -> output {}: expected token {:?}, got {:?}; significant tokens, punctuation jointness or protected contents changed",
                location(before, input),
                location(after, output),
                expected
                    .get(index)
                    .map(|t| t.0.chars().take(80).collect::<String>())
                    .unwrap_or_else(|| "<end of file>".into()),
                actual
                    .get(index)
                    .map(|t| t.0.chars().take(80).collect::<String>())
                    .unwrap_or_else(|| "<end of file>".into())
            ),
            });
    }
    if contents_before != contents_after
    {
        let index = contents_before
            .iter()
            .zip(&contents_after)
            .position(|(a, b)| a != b)
            .unwrap_or(contents_before.len().min(contents_after.len()));
        let common = contents_before
            .get(index)
            .zip(contents_after.get(index))
            .map_or(0, |(a, b)|
            {
                a
                    .chars()
                    .zip(b.chars())
                    .take_while(|(a, b)| a == b)
                    .map(|(ch, _)| ch.len_utf8())
                    .sum::<usize>()
            });
        let input = protected_before
            .get(index)
            .map_or(before.len(), |r| r.start + common);
        let output = protected_after
            .get(index)
            .map_or(after.len(), |r| r.start + common);
        return Err(Error::Validation
            {
                pass,
                message: format!(
                "input {} -> output {}: protected contents changed",
                location(before, input),
                location(after, output)
            ),
            });
    }
    Ok(())
}

fn location(source: &str, byte: usize) -> String
{
    let prefix = &source[..byte];
    let line = prefix
        .bytes()
        .filter(|b| *b == b'\n')
        .count()
               + 1;
    let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    format!("{line}:{column}")
}

/// Format in a fixed order; only validated, idempotent output is returned.
/// Rustfmt is bypassed for files with opaque regions; local passes honor protected byte ranges.
pub fn format(source: &str, config: &Config) -> Result<String, Error>
{
    config.validate()?;
    let mut current = source.to_owned();
    let mut seen    = Vec::new();
    for _ in 0..4
    {
        let output = format_once(&current, config)?;
        if output == current
        {
            return Ok(output);
        }
        if seen.contains(&output)
        {
            break;
        }
        seen.push(current);
        current = output;
    }
    Err(Error::Validation
        {
            pass:    "formatting pipeline",
            message: "layout did not reach an idempotent result within four passes".into(),
        })
}

fn format_once(source: &str, config: &Config) -> Result<String, Error>
{
    let tree = parse(source)?;
    let preprocessed = if config.backend.rustfmt
        && !requires_preservation(&tree, source)
    {
        let output = rustfmt::run(source, config)?;
        validate_rustfmt(source, &output)?;
        output
    }
    else
    {
        source.into()
    };
    let braced      = braces::run(&preprocessed, config)?;
    let wrapped     = expressions::lists(&braced, config)?;
    let numbered    = numeric::run(&wrapped, config)?;
    let aligned     = alignment::run(&numbered, config)?;
    let expressions = expressions::run(&aligned, config)?;
    let commented   = comments::run(&expressions, config)?;
    whitespace::run(&commented, config)
}

#[cfg(test)]
mod tests
{
    use super::*;
    #[test]
    fn independent_mode_and_protection()
    {
        for source in [
            "",
            "fn f( ){ }\r\n",
            "fn café(){ let x = r#\"  raw\"#; }",
            "#[rustfmt::skip]\nfn f( ){ }",
            "fn f(){ m!( a   b ); }",
        ]
        {
            let out = format(source, &Config::preset("preserve").unwrap()).unwrap();
            assert_eq!(source, out);
            assert_eq!(
                format(&out, &Config::preset("preserve").unwrap()).unwrap(),
                out
            );
        }
        assert!(format("fn x(", &Config::default()).is_err());
    }
    #[test]
    fn refuses_unsafe_transformations()
    {
        for (a, b) in [
            ("fn f(){let x=1;}", "fn f(){let x=2;}"),
            ("fn f(){/* a */}", "fn f(){/* b */}"),
            ("fn f(){}", "fn f( {}"),
            ("fn f(){m!(a  b);}", "fn f(){m!(a b);}"),
        ]
        {
            assert!(validate(a, b, "test").is_err());
        }
    }
}

#[cfg(test)]
mod advanced_validation_tests
{
    use super::*;
    #[test]
    fn numeric_validation_rejects_value_radix_suffix_and_protected_changes()
    {
        let source = "const A:u32=0xdead_beef;";
        validate_numeric(source, "const A:u32=0xDEAD_BEEF;").unwrap();
        for changed in [
            "const A:u32=0xDEAD_BEE0;",
            "const A:u32=3735928559;",
            "const A:u32=0xdead_beefu64;",
        ]
        {
            assert!(validate_numeric(source, changed).is_err());
        }
        assert!(
            validate_numeric(
                "// rustfmt-next: off\nconst A:u32=0xab;",
                "// rustfmt-next: off\nconst A:u32=0xAB;"
            )
            .is_err()
        );
    }
}
