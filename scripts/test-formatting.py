#!/usr/bin/env python3
"""Exercise rustfmt-next on temporary copies and emit reproducible JSON/Markdown.

Python 3.11+. Standard library only. Never formats or installs config in the
original project. Copied trees/configs and logs are retained for investigation.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import copy
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CONFIG = ROOT / "tests/configs/prism-stress/rustfmt-next.toml"
SKIP = {"target", ".git", ".hg", ".svn", "node_modules", "__pycache__"}


def parse_args():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path, help="Cargo project/workspace to copy")
    parser.add_argument("--binary", default=shutil.which("rustfmt-next"), help="CLI path; defaults to PATH")
    parser.add_argument("--config", type=Path, default=CONFIG, help="stress TOML template")
    parser.add_argument("--output", type=Path, default=ROOT / "reports/prism-custom")
    parser.add_argument("--timeout", type=float, default=90, help="seconds per command")
    parser.add_argument("--jobs", type=int, default=4, help="parallel per-file test processes")
    parser.add_argument("--quick", action="store_true", help="batch commands only, no per-file matrix")
    args = parser.parse_args()
    if args.jobs < 1 or args.timeout <= 0:
        parser.error("--jobs and --timeout must be positive")
    if not args.binary:
        parser.error("rustfmt-next not found; supply --binary /absolute/path")
    args.binary = str(Path(shutil.which(args.binary) or args.binary).resolve())
    if not Path(args.binary).is_file() or not os.access(args.binary, os.X_OK):
        parser.error("--binary must be an executable file")
    args.project = args.project.resolve(strict=True)
    args.output = args.output.resolve()
    if not (args.project / "Cargo.toml").is_file():
        parser.error("project must contain Cargo.toml")
    if args.output == args.project or args.project in args.output.parents:
        parser.error("--output must be outside the original project")
    return args


def digest_tree(folder):
    """All regular source/config bytes, excluding build/VCS/cache directories."""
    result = {}
    def visit(directory):
        for path in sorted(directory.iterdir()):
            if path.name in SKIP:
                continue
            relative = str(path.relative_to(folder))
            if path.is_symlink():
                result[relative] = "symlink:" + str(path.readlink())
            elif path.is_dir():
                visit(path)
            elif path.is_file():
                result[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    visit(folder)
    return result


def dump_toml(settings):
    """Serialize the supported configuration's scalar/list/table data with stdlib."""
    lines = []
    def scalar(value):
        if isinstance(value, (str, bool, int, float, list)):
            return json.dumps(value, ensure_ascii=True, allow_nan=False)
        raise ValueError(f"Unsupported template value: {type(value).__name__}")
    def table(mapping, path):
        if path:
            lines.append("[" + ".".join(json.dumps(key) for key in path) + "]")
        for key, value in mapping.items():
            if not isinstance(value, dict): lines.append(f"{json.dumps(key)} = {scalar(value)}")
        lines.append("")
        for key, value in mapping.items():
            if isinstance(value, dict): table(value, path + [key])
    table(settings, [])
    return "\n".join(lines)


def main():
    args = parse_args()
    template = args.config.read_text()
    tomllib.loads(template)
    args.output.mkdir(parents=True, exist_ok=True)
    logs = args.output / "logs"
    logs.mkdir(exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="rustfmt-next-stress-"))
    original = digest_tree(args.project)
    baseline = work / "baseline"
    shutil.copytree(args.project, baseline, ignore=lambda _, names: [n for n in names if n in SKIP], symlinks=True)
    # Cargo/ignore recognizes a repository marker without copying original VCS state.
    (baseline / ".git").mkdir()
    files = sorted(Path(name) for name in original if name.endswith(".rs") and not (baseline / name).is_symlink())
    command_log = []
    tool_bin = work / "bin"
    tool_bin.mkdir()
    shim = tool_bin / ("cargo-fmt-next.exe" if os.name == "nt" else "cargo-fmt-next")
    shutil.copy2(args.binary, shim)
    environment = dict(os.environ, PATH=str(tool_bin) + os.pathsep + os.environ.get("PATH", ""))

    def run(command, cwd, label, input_text=None):
        start = time.monotonic()
        try:
            proc = subprocess.run(command, cwd=cwd, input=None if input_text is None else input_text.encode("utf-8"), capture_output=True, timeout=args.timeout, env=environment)
            code = proc.returncode
            stderr = proc.stderr.decode("utf-8", errors="replace")
            try:
                stdout = proc.stdout.decode("utf-8")
            except UnicodeDecodeError:
                code, stdout = "invalid-utf8", proc.stdout.decode("utf-8", errors="replace")
                stderr += "\nFormatter emitted invalid UTF-8."
        except subprocess.TimeoutExpired as error:
            code = "timeout"
            stdout = error.stdout or ""
            stderr = error.stderr or ""
            if isinstance(stdout, bytes): stdout = stdout.decode(errors="replace")
            if isinstance(stderr, bytes): stderr = stderr.decode(errors="replace")
            stderr += "\nCommand timed out."
        safe = "".join(c if c.isalnum() or c in "-_." else "_" for c in label)
        (logs / f"{safe}.stdout").write_bytes(stdout.encode("utf-8"))
        (logs / f"{safe}.stderr").write_text(stderr)
        result = dict(label=label, command=list(map(str, command)), cwd=str(cwd), code=code,
                      seconds=round(time.monotonic() - start, 3), stderr=stderr,
                      stdout_sha256=hashlib.sha256(stdout.encode()).hexdigest(), stdout_bytes=len(stdout.encode()))
        command_log.append(result)
        return result, stdout

    def invoke(folder, flags, label, input_text=None):
        return run([args.binary, *flags], folder, label, input_text)

    # Build variants structurally: comments/spacing in user templates do not matter.
    parsed_template = tomllib.loads(template)
    profiles = {}
    for name in ["native-parallel", "native-serial", "rustfmt", "crlf-tabs-trailing"]:
        settings = copy.deepcopy(parsed_template)
        settings.setdefault("backend", {})["rustfmt"] = name == "rustfmt"
        settings.setdefault("performance", {}).update(parallel=name != "native-serial", threads=1 if name == "native-serial" else 4)
        if name == "crlf-tabs-trailing":
            settings.setdefault("general", {}).update(newline_style="Windows", hard_tabs=True)
            settings.setdefault("expressions", {})["binary_operator_position"] = "Trailing"
        profiles[name] = dump_toml(settings)
    summary = []
    snapshots = {}
    for profile, config in profiles.items():
        folder = work / profile
        shutil.copytree(baseline, folder, symlinks=True)
        (folder / "rustfmt-next.toml").write_text(config)
        saved_config = args.output / "configs" / profile
        saved_config.mkdir(parents=True, exist_ok=True)
        (saved_config / "rustfmt-next.toml").write_text(config)
        # Never follow copied symlinks into the user's real source tree.
        for link in folder.rglob("*"):
            if link.is_symlink(): link.unlink()
        before = digest_tree(folder)
        batch = {}
        for mode, flags in [("print-config", ["--print-config"]), ("check", ["--all", "--check"]), ("diff", ["--all", "--diff"]), ("write", ["--all"])]:
            result, _ = invoke(folder, flags, f"{profile}-{mode}")
            batch[mode] = result["code"]
            if mode != "write" and digest_tree(folder) != before:
                raise AssertionError(f"Read-only mode modified input: {profile}/{mode}")
        if batch["write"] != 0 and digest_tree(folder) != before:
            raise AssertionError(f"Failed batch modified source: {profile}")
        if batch["write"] == 0:
            once = digest_tree(folder)
            for mode, flags in [("check-after", ["--all", "--check"]), ("write-again", ["--all"]), ("diff-after", ["--all", "--diff"]), ("cargo-check", ["fmt-next", "--all", "--check"])]:
                if mode == "cargo-check":
                    # Route cargo's external subcommand to exactly the selected build.
                    result, _ = run(["cargo", "fmt-next", "--all", "--check"], folder, f"{profile}-{mode}")
                else:
                    result, output = invoke(folder, flags, f"{profile}-{mode}")
                    if mode == "diff-after" and result["code"] == 0 and output:
                        raise AssertionError("Stable --diff emitted output")
                batch[mode] = result["code"]
            if digest_tree(folder) != once:
                batch["idempotent-write"] = "changed"
            snapshots[profile] = {str(f): hashlib.sha256((folder / f).read_bytes()).hexdigest() for f in files if (folder / f).is_file()}
        # Per-file checks use untouched baseline bytes and the profile config explicitly.
        def one_file(path):
            label = f"{profile}-{path}"
            flags = ["--config-path", str(folder / "rustfmt-next.toml")]
            result, formatted = invoke(baseline, ["--stdout", str(path), *flags], label + "-stdout")
            item = dict(file=str(path), code=result["code"], stderr=result["stderr"])
            if result["code"] == 0:
                again, second = invoke(baseline, ["--stdin", *flags], label + "-stdin", formatted)
                item["stable"] = again["code"] == 0 and second == formatted
                if not item["stable"]: item["second_error"] = again["stderr"]
                item["output_sha256"] = hashlib.sha256(formatted.encode()).hexdigest()
            return item
        if args.quick:
            per_file = []
        else:
            with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
                per_file = list(pool.map(one_file, files))
        summary.append(dict(profile=profile, batch=batch, per_file=per_file,
                            passed=sum(r["code"] == 0 and r.get("stable", False) for r in per_file),
                            failed=sum(r["code"] != 0 or not r.get("stable", False) for r in per_file)))
        print(profile, batch, f"files: {summary[-1]['passed']} passed, {summary[-1]['failed']} failed", flush=True)

    if original != digest_tree(args.project):
        raise RuntimeError("Original source changed during test; investigate external/concurrent writes")
    parallel = {r["file"]: (r["code"], r.get("stable"), r.get("output_sha256")) for r in summary[0]["per_file"]}
    serial = {r["file"]: (r["code"], r.get("stable"), r.get("output_sha256")) for r in summary[1]["per_file"]}
    deterministic = parallel == serial
    if args.quick:
        deterministic = snapshots.get("native-parallel") == snapshots.get("native-serial") if "native-parallel" in snapshots and "native-serial" in snapshots else None
    failures = sum(item["failed"] for item in summary)
    report = dict(project=str(args.project), workdir=str(work), binary=args.binary, template=str(args.config.resolve()), rust_files=len(files), original_unchanged=True,
                  serial_parallel_identical=deterministic, profiles=summary,
                  commands=sorted(command_log, key=lambda row: row["label"]))
    (args.output / "report.json").write_text(json.dumps(report, indent=2))
    lines = ["# Custom formatting stress battery", "", f"Project: `{args.project}`", f"Temporary copies: `{work}`", f"Rust files: {len(files)}; commands: {len(command_log)}; original bytes unchanged.", "", "| Profile | Write exit | Files stable | Files failed |", "| --- | --- | --- | --- |"]
    for item in summary:
        lines.append(f"| {item['profile']} | {item['batch']['write']} | {item['passed']} | {item['failed']} |")
    lines += ["", f"Serial/parallel per-file outputs identical: {deterministic}.", "", "Exit 1 in an initial check/diff means expected formatting differences. Exit 2–5 or timeout is an error. This campaign checks formatting/validation/idempotence, not compilation of Prism."]
    for item in summary:
        for failure in item["per_file"]:
            if failure["code"] != 0 or not failure.get("stable", False):
                lines += ["", f"## {item['profile']} — {failure['file']}", "```text", failure["stderr"] or failure.get("second_error", "Second-pass output differs"), "```"]
    (args.output / "report.md").write_text("\n".join(lines) + "\n")
    print(f"Report: {args.output / 'report.md'}; {len(command_log)} commands; original unchanged.")
    return 1 if failures or deterministic is False or any(any(code != 0 for key, code in r["batch"].items() if key not in ("check", "diff")) or any(r["batch"][key] not in (0, 1) for key in ("check", "diff")) for r in summary) else 0


if __name__ == "__main__":
    raise SystemExit(main())
