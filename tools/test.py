"""Run from the repository root. No device access."""

import argparse
import json
import os
from pathlib import Path
import shlex
import socket
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent / "palm-os"))
from check_trace import check_trace


JOBS = {
    "file": ("Offline PDB/PRC inspection", "Cargo", ["cargo test --test file"]),
    "vfs": ("VFS CLI", "Cargo, free 127.0.0.1:14238", ["cargo test --test vfs"]),
    "quick": ("General regression", "Cargo, free 127.0.0.1:14238",
              ["cargo build", "cargo test"]),
    "trace": ("Offline m130 SLP frames", "--input PATH (UTF-8)", ["check_trace"]),
}
PYTHON = "python" if sys.platform == "win32" else "python3"


def run(job, path, result):
    root = Path("target/test-tools")
    root.mkdir(parents=True, exist_ok=True)
    folder = Path(tempfile.mkdtemp(prefix=job + "-", dir=root))
    result["evidence"] = Path(os.path.relpath(folder)).as_posix()
    while result["pending"]:
        step = result["step"] = result["pending"].pop(0)
        if job == "trace":
            if not path.is_file():
                raise OSError("input must be a regular file")
            checked, skipped = check_trace(path)
            result["reason"] = f"{checked} frames checked, {skipped} pre-CMP frames skipped"
            if not checked:
                return 2
        else:
            if step in ("cargo test", "cargo test --test vfs"):
                with socket.socket() as probe:
                    if sys.platform == "win32":
                        probe.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
                    else:
                        # Match Rust TcpListener when a previous VFS run left TIME_WAIT.
                        probe.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                    try:
                        probe.bind(("127.0.0.1", 14238))
                    except OSError as error:
                        raise OSError(f"127.0.0.1:14238 unavailable: {error}") from error
            log = folder / (step.replace(" ", "-") + ".log")
            with log.open("wb") as output:
                code = subprocess.run(step.split(), stdout=output, stderr=subprocess.STDOUT).returncode
            if code:
                result["reason"] = f"exit {code}, see {log.name}"
                return 1
    result["step"] = None
    return 0


class UsageError(Exception):
    pass


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise UsageError(message)


def main():
    parser = Parser(allow_abbrev=False)
    parser.add_argument("action", choices=("list", "run"), nargs="?")
    parser.add_argument("job", choices=JOBS, nargs="?")
    parser.add_argument("--input", type=Path)
    parser.add_argument("--json", action="store_true")
    if len(sys.argv) == 1:
        parser.print_help()
        return 0
    result = dict(job=None, step="arguments", pending=[], reason="", evidence=None,
                  rerun=[PYTHON, "tools/test.py", *sys.argv[1:]])
    try:
        args = parser.parse_args()
        job = result["job"] = args.job
        if args.action == "list" and not job and not args.input:
            jobs = {name: dict(use=use, requires=req, steps=steps,
                               command=f"{PYTHON} tools/test.py run {name}" +
                               (" --input PATH" if name == "trace" else ""))
                    for name, (use, req, steps) in JOBS.items()}
            if args.json:
                print(json.dumps(jobs))
            else:
                for name, info in jobs.items():
                    print(f"{name}: {info['use']} ({info['requires']})\n  {info['command']} -> {', '.join(info['steps'])}")
            return 0
        if args.action != "run" or not job or (job == "trace") != bool(args.input):
            raise UsageError("use list or run JOB; --input PATH is required only for trace")
        result["pending"] = JOBS[job][2].copy()
        result["step"] = "setup"
        code = run(job, args.input, result)
    except (UsageError, OSError, ValueError) as error:
        result["reason"] = str(error)
        code = 1 if isinstance(error, ValueError) else 2

    result["status"] = ("PASS", "FAIL", "UNVERIFIED")[code]
    if result["evidence"]:
        try:
            (Path(result["evidence"]) / "result.json").write_text(json.dumps(result), encoding="utf8")
        except OSError as error:
            code = 2
            result.update(status="UNVERIFIED", step="save result", reason=str(error))
    if "--json" in sys.argv:
        print(json.dumps(result))
    else:
        print(result["status"], result["job"], result["step"] or "", result["reason"])
        print("Evidence:", result["evidence"] or "-", "Pending:", ", ".join(result["pending"]) or "-")
        join = subprocess.list2cmdline if sys.platform == "win32" else shlex.join
        print("Rerun:", join(result["rerun"]))
    return code


if __name__ == "__main__":
    sys.exit(main())
