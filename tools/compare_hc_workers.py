"""Compare Rust and upstream LZ4 HC with the same Linux CPU and worker limits."""

import argparse
import os
from pathlib import Path
import resource
from statistics import median
import subprocess
import tempfile
import time


def cpu_seconds():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def compare(args, directory):
    cpus = sorted(os.sched_getaffinity(0))
    if not all(1 <= n <= len(cpus) for n in args.workers):
        raise SystemExit(f"Select between 1 and {len(cpus)} workers")
    output = directory / "frame.lz4"
    reference = directory / "reference.lz4"
    level = str(args.level)
    # Prime the file cache and obtain a reference outside the timed region.
    subprocess.run([args.upstream, "-q", "-T1", "-" + level, "-f",
                    args.input, reference], check=True)

    results = {}
    for trial in range(3):
        for count in args.workers:
            affinity = ",".join(map(str, cpus[:count]))
            workers = f"-T{count}"
            commands = [
                ("rust", [args.rust, workers, "-l", level]),
                ("upstream", [args.upstream, "-q", workers, "-" + level]),
            ]
            if args.previous:
                commands.append(("previous", [args.previous, workers, "-l", level]))
            if count == 1 and args.baseline:
                # The pre-worker Rust CLI runs the same jobs on the caller.
                commands.append(("baseline", [args.baseline, "-l", level]))
            offset = trial % len(commands)
            for name, command in commands[offset:] + commands[:offset]:
                cmd = ["taskset", "-c", affinity, *command, "-f", args.input, output]
                cpu = cpu_seconds()
                start = time.monotonic()
                subprocess.run(cmd, check=True)
                elapsed = time.monotonic() - start
                used = cpu_seconds() - cpu
                subprocess.run(["cmp", output, reference], check=True)
                results.setdefault((count, name), []).append((elapsed, used))
                print(f"run {trial + 1}  {count}  {name}  {elapsed:.3f}  {used:.3f}",
                      flush=True)

    print("workers  CLI  median_wall_s  median_cpu_s")
    for (count, name), samples in results.items():
        wall, cpu = map(median, zip(*samples))
        print(f"{count}  {name}  {wall:.3f}  {cpu:.3f}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("--rust", default="target/release/lz4")
    parser.add_argument("--upstream", default="upstream/lz4-1.12.0/lz4")
    builds = parser.add_mutually_exclusive_group()
    builds.add_argument("--previous", help="another Rust CLI supporting -T")
    builds.add_argument("--baseline", help="synchronous Rust CLI from 65ded0c")
    parser.add_argument("--level", type=int, choices=range(2, 13), default=12)
    parser.add_argument("--workers", type=int, nargs="+", default=[1])
    with tempfile.TemporaryDirectory() as work:
        compare(parser.parse_args(), Path(work))
