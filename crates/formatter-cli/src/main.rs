use clap::Parser;
use formatter_config::{Config, FILE_NAME};
use formatter_core::{Error, format};
use rayon::prelude::*;
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

#[derive(Debug, Parser)]
#[command(
    name = "rustfmt-next",
    version,
    about = "Conservative, syntax-aware Rust formatter with vertical alignment"
)]
struct Args {
    /// Rust files or directories; defaults to the current directory.
    paths: Vec<PathBuf>,
    #[arg(long, conflicts_with_all=["stdin", "stdout", "init", "print_config", "explain_config", "list_presets"])]
    check: bool,
    #[arg(long, conflicts_with_all=["stdin", "stdout", "init", "print_config", "explain_config", "list_presets"])]
    diff: bool,
    #[arg(long, conflicts_with_all=["paths", "stdout", "all", "init", "print_config", "explain_config", "list_presets"])]
    stdin: bool,
    #[arg(long, conflicts_with_all=["all", "init", "print_config", "explain_config", "list_presets"])]
    stdout: bool,
    #[arg(long)]
    config_path: Option<PathBuf>,
    #[arg(long)]
    preset: Option<String>,
    /// Number of formatting workers (0 selects up to eight available CPUs).
    #[arg(long)]
    threads: Option<usize>,
    /// Edition forwarded by editor integrations; currently only 2024 is supported.
    #[arg(long)]
    edition: Option<String>,
    /// Virtual input path for nearest-parent configuration discovery with stdin.
    #[arg(long, requires = "stdin")]
    stdin_filepath: Option<PathBuf>,
    #[arg(long)]
    max_width: Option<usize>,
    #[arg(long)]
    tab_spaces: Option<usize>,
    #[arg(long, action=clap::ArgAction::Set)]
    hard_tabs: Option<bool>,
    #[arg(long, action=clap::ArgAction::Set)]
    backend_rustfmt: Option<bool>,
    /// Recursively process all Rust files under the Cargo workspace root.
    #[arg(long, conflicts_with = "paths")]
    all: bool,
    /// Create a configuration without replacing an existing file.
    #[arg(long, conflicts_with_all=["paths", "all", "print_config", "explain_config", "list_presets"])]
    init: bool,
    #[arg(long, conflicts_with_all=["paths", "all", "explain_config", "list_presets"])]
    print_config: bool,
    #[arg(long, conflicts_with_all=["paths", "all", "list_presets"])]
    explain_config: bool,
    #[arg(long, conflicts_with_all=["paths", "all"])]
    list_presets: bool,
}

fn configuration_error(error: formatter_config::Error) -> Error
{
    match error
    {
        formatter_config::Error::Io(e) => Error::Io(e),
        other                          => Error::Config(other),
    }
}
fn load(args: &Args, directory: &Path) -> Result<Config, Error>
{
    let path = match &args.config_path
    {
        Some(p) => Some(p.clone()),
        None    => formatter_config::discover(directory).map_err(configuration_error)?,
    };
    let text = match path
    {
        Some(p) => fs::read_to_string(p)?,
        None    => String::new(),
    };
    Ok(Config::from_toml_with_overrides(
            &text,
            args.preset.as_deref(),
            |config| apply_overrides(args, config),
        )?)
}

fn apply_overrides(args: &Args, config: &mut Config)
{
    if let Some(v) = args.threads
    {
        config.performance.threads = v;
    }
    if let Some(v) = &args.edition
    {
        config.general.edition = v.clone();
    }
    if let Some(v) = args.max_width
    {
        config.general.max_width = v;
    }
    if let Some(v) = args.tab_spaces
    {
        config.general.tab_spaces = v;
    }
    if let Some(v) = args.hard_tabs
    {
        config.general.hard_tabs = v;
    }
    if let Some(v) = args.backend_rustfmt
    {
        config.backend.rustfmt = v;
    }
}

fn workspace_root() -> Result<PathBuf, Error>
{
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .output()?;
    if !output.status.success()
    {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr).trim()).into());
    }
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(io::Error::other)?;
    value["workspace_root"]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("cargo metadata did not return workspace_root").into())
}
fn files(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>, Error>
{
    let mut found = BTreeSet::new();
    for path in paths
    {
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.file_type().is_symlink()
        {
            return Err(io::Error::other(format!("refusing symlink {}", path.display())).into());
        }
        if metadata.is_file()
        {
            if path
                .extension()
                .is_none_or(|e| e != "rs")
            {
                return Err(
                    io::Error::other(format!("expected a .rs file: {}", path.display())).into(),
                );
            }
            found.insert(fs::canonicalize(path)?);
        }
        else if metadata.is_dir()
        {
            let walk = ignore::WalkBuilder::new(path)
                .follow_links(false)
                .add_custom_ignore_filename(".rustfmt-nextignore")
                .filter_entry(|e|
                {
                    !e
                        .file_type()
                        .is_some_and(|t| t.is_dir())
                    || !matches!(e.file_name().to_str(), Some("target" | ".git"))
                })
                .build();
            for entry in walk
            {
                let entry = entry.map_err(io::Error::other)?;
                if let Some(error) = entry.error()
                {
                    return Err(io::Error::other(error.to_string()).into());
                }
                if entry
                    .file_type()
                    .is_some_and(|t| t.is_file())
                    && entry
                        .path()
                        .extension()
                        .is_some_and(|e| e == "rs")
                {
                    found.insert(fs::canonicalize(entry.path())?);
                }
            }
        }
        else
        {
            return Err(io::Error::other("expected a regular file or directory").into());
        }
    }
    Ok(found.into_iter().collect())
}

fn atomic_write(path: &Path, original: &str, output: &str) -> Result<(), Error>
{
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
    {
        return Err(io::Error::other("destination is not a regular file").into());
    }
    if metadata.permissions().readonly()
    {
        return Err(
            io::Error::new(io::ErrorKind::PermissionDenied, "destination is read-only").into(),
        );
    }
    let mut temporary = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    temporary.write_all(output.as_bytes())?;
    temporary
        .as_file()
        .set_permissions(metadata.permissions())?;
    temporary.as_file().sync_all()?;
    if fs::read_to_string(path)? != original
    {
        return Err(
            io::Error::other("source changed while formatting; refusing to overwrite").into(),
        );
    }
    temporary
        .persist(path)
        .map_err(|e| e.error)?;
    Ok(())
}

fn run(args: Args) -> Result<bool, Error>
{
    if args.list_presets
    {
        println!(
            "default   Conservative Rustfmt baseline\nsystems   Allman, alignment, hexadecimal grouping and vertical conditions\ngpuopen   Systems style with operator-start alignment\ncompact   KR with automatic wrapping\npreserve  Preserve layout without a backend (explicit options may override)"
        );
        return Ok(false);
    }
    if args.explain_config
    {
        print!("{}", formatter_config::REFERENCE);
        return Ok(false);
    }
    let cwd = std::env::current_dir()?;
    if args.init
    {
        let mut config = Config::preset(args.preset.as_deref().unwrap_or("default"))?;
        apply_overrides(&args, &mut config);
        config.validate()?;
        let path = args.config_path.as_deref().unwrap_or(Path::new(FILE_NAME));
        let mut temporary = tempfile::NamedTempFile::new_in(
            path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )?;
        temporary.write_all(config.to_toml()?.as_bytes())?;
        temporary.as_file().sync_all()?;
        temporary
            .persist_noclobber(path)
            .map_err(|e| e.error)?;
        return Ok(false);
    }
    if args.print_config
    {
        print!("{}", load(&args, &cwd)?.to_toml()?);
        return Ok(false);
    }
    if args.stdin
    {
        let input_directory = args
            .stdin_filepath
            .as_ref()
            .map(|p|
            {
                if p.is_absolute()
                {
                    p.clone()
                }
                else
                {
                    cwd.join(p)
                }
            });
        let config = load(
            &args,
            input_directory
                .as_deref()
                .and_then(Path::parent)
                .unwrap_or(&cwd),
        )?;
        let mut source = String::new();
        io::stdin().read_to_string(&mut source)?;
        let output = format(&source, &config)?;
        io::stdout().write_all(output.as_bytes())?;
        return Ok(false);
    }
    if args.stdout
        && (args.paths.len() != 1
        || !args.paths[0].is_file())
    {
        return Err(io::Error::other("--stdout requires exactly one Rust file").into());
    }
    let paths = if args.all
    {
        vec![workspace_root()?]
    }
    else if args.paths.is_empty()
    {
        vec![cwd.clone()]
    }
    else
    {
        args.paths.clone()
    };
    let files = files(paths)?;
    if files.is_empty()
    {
        load(&args, &cwd)?;
    }
    let mut tasks  = Vec::new();
    let mut groups = std::collections::BTreeMap::<usize, Vec<usize>>::new();
    for path in files
    {
        let source = fs::read_to_string(&path)?;
        let config = load(&args, path.parent().unwrap())?;
        let workers = if !config.performance.parallel
        {
            1
        }
        else if config.performance.threads == 0
        {
            std::thread::available_parallelism()
                .map_or(1, usize::from)
                .min(8)
        }
        else
        {
            config.performance.threads
        };
        groups.entry(workers).or_default().push(tasks.len());
        tasks.push((path, source, config));
    }
    let mut results: Vec<Option<Result<String, Error>>> =
        std::iter::repeat_with(|| None).take(tasks.len()).collect();
    // Indexed collection preserves deterministic diagnostics and output despite workers.
    for (workers, indices) in groups
    {
        let process = |index: &usize| (*index, format(&tasks[*index].1, &tasks[*index].2));
        let finished: Vec<_> = if workers == 1
        {
            indices.iter().map(process).collect()
        }
        else
        {
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(workers)
                .build()
                .map_err(io::Error::other)?;
            pool.install(|| indices.par_iter().map(process).collect())
        };
        for (index, result) in finished
        {
            results[index] = Some(result);
        }
    }
    let mut changes = Vec::new();
    // Validate the entire batch before performing the first write.
    for ((path, source, _), result) in tasks.into_iter().zip(results)
    {
        let output = result
            .expect("every scheduled formatting task returned a result")
            .inspect_err(|_| eprintln!("{}:", path.display()))?;
        if args.stdout
        {
            io::stdout().write_all(output.as_bytes())?;
        }
        if source != output
        {
            changes.push((path, source, output));
        }
    }
    for (path, source, output) in &changes
    {
        if args.diff
        {
            let name = path.to_string_lossy();
            print!(
                "{}",
                similar::TextDiff::from_lines(source, output)
                    .unified_diff()
                    .header(&format!("a/{name}"), &format!("b/{name}"))
            );
        }
        else if args.check
        {
            eprintln!("Would reformat {}", path.display());
        }
        else if !args.stdout
        {
            atomic_write(path, source, output)?;
        }
    }
    Ok((args.check || args.diff) && !changes.is_empty())
}
fn main() -> ExitCode
{
    let mut arguments: Vec<_> = std::env::args_os().collect();
    if arguments
        .get(1)
        .is_some_and(|s| s == "fmt-next")
    {
        arguments.remove(1);
    }
    let args = Args::parse_from(arguments);
    match run(args)
    {
        Ok(changed) => ExitCode::from(u8::from(changed)),
        Err(error) =>
        {
            eprintln!("rustfmt-next: {error}");
            ExitCode::from(match error
                {
                    Error::Config(_)         => 2,
                    Error::Syntax(_)         => 3,
                    Error::Validation { .. } => 4,
                    Error::Io(_)             => 5,
                })
        }
    }
}
