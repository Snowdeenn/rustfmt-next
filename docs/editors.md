# Editor integrations

Build/install the local CLI and ensure rustfmt-next is on the editor's PATH.
Use stdin/stdout formatting; only the 2024 edition is accepted. These configurations
are supplied for testing; live editor applications were not exercised here.

## VS Code and rust-analyzer

The repository includes .vscode/settings.json:

```json
{
  "editor.formatOnSave": true,
  "[rust]": { "editor.defaultFormatter": "rust-lang.rust-analyzer" },
  "rust-analyzer.rustfmt.overrideCommand": ["rustfmt-next", "--stdin"]
}
```

The override exchanges source/result through standard streams. In the inspected
implementation, a custom command gets its configured arguments and runs from the
input file's directory; the default rustfmt branch's automatic edition/range
arguments are separate. Thus parent config discovery works for ordinary saved
files, and the override should include --stdin. See the [official configuration](https://rust-analyzer.github.io/book/configuration.html#rust-analyzerrustfmtoverridecommand)
and [implementation](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/handlers/request.rs).
For non-file buffers/custom runners, supply --config-path or --stdin-filepath.
Range formatting and rustfmt-specific unstable arguments are unsupported.

## Neovim

With nvim-lspconfig, set rust_analyzer.settings['rust-analyzer'].rustfmt.overrideCommand
to { 'rustfmt-next', '--stdin' }. Or configure your formatter runner to send the
buffer on stdin and replace it with stdout, passing --stdin-filepath for the buffer
path. Preserve stderr for diagnostics and keep the original buffer on nonzero exit.

## Helix

Use [Helix's formatter settings](https://docs.helix-editor.com/languages.html) in languages.toml:

```toml
[[language]]
name = "rust"
auto-format = true
formatter = { command = "rustfmt-next", args = ["--stdin"] }
```

## Zed

Use the rust-analyzer override above, or this [external formatter configuration](https://zed.dev/docs/configuring-languages#formatting):

```json
{
  "languages": {
    "Rust": {
      "formatter": {
        "external": {
          "command": "rustfmt-next",
          "arguments": ["--stdin", "--stdin-filepath", "{buffer_path}"]
        }
      }
    }
  }
}
```

This whole-buffer command uses the file path for configuration discovery.

## RustRover

Use a configured external tool/script calling rustfmt-next --stdout on the current
Rust file and apply its stdout only on success, or run --check/--diff from the IDE
terminal. There is no claim of a built-in drop-in Rustfmt replacement setting.
Avoid an in-place external command racing the IDE's unsaved buffer.

## Emacs

For lsp-mode/rust-analyzer, use the [documented override variable](https://emacs-lsp.github.io/lsp-mode/page/lsp-rust-analyzer/#lsp-rust-analyzer-rustfmt-override-command):

```elisp
(setq lsp-rust-analyzer-rustfmt-override-command ["rustfmt-next" "--stdin"])
```
 A custom buffer formatter can use the same stdin/stdout
contract with --stdin-filepath and must retain the original buffer on error.

## Git hooks and GitHub Actions

A local pre-commit hook can run rustfmt-next --check (review the scope/ignore file).
Use a copy or git worktree for initial testing. To test CI locally, run the commands
in docs/local-testing.md; .github/workflows/ci.yml runs the build/test/Clippy matrix.
No publication or public release workflow is enabled.
