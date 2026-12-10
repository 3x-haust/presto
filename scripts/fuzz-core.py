#!/usr/bin/env python3
"""Run successive seed ranges and stop at the deadline or the first failure."""

import argparse
import json
from datetime import datetime
import os
from pathlib import Path
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--until", required=True, type=datetime.fromisoformat,
                        help="ISO 8601 deadline with an explicit UTC offset")
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--batch-size", type=int, default=256)
    parser.add_argument("--pause", type=int, default=0, help="seconds between batches")
    args = parser.parse_args()
    if args.until.utcoffset() is None:
        parser.error("--until requires a UTC offset")
    if args.seed < 0 or args.seed >= 2**64 or args.batch_size <= 0 or args.pause < 0:
        parser.error("invalid seed, batch size, or pause")
    repo = Path(__file__).resolve().parents[1]
    deadline = args.until.timestamp()
    if time.time() >= deadline:
        return 0
    build = subprocess.run(
        ["cargo", "test", "--locked", "-p", "presto-core", "--test", "fuzz_properties",
         "--no-run", "--message-format=json-render-diagnostics"],
        cwd=repo, stdout=subprocess.PIPE, text=True,
    )
    if build.returncode:
        return build.returncode
    artifacts = (json.loads(line) for line in build.stdout.splitlines())
    binary = next(event["executable"] for event in artifacts
                  if event.get("executable") and event["target"]["name"] == "fuzz_properties")
    seed = args.seed
    while time.time() < deadline and seed < 2**64:
        count = min(args.batch_size, 2**64 - seed)
        env = dict(os.environ, PRESTO_FUZZ_SEED=str(seed), PRESTO_FUZZ_CASES=str(count))
        stamp = datetime.now().astimezone().isoformat(timespec="seconds")
        print(f"{stamp} starting seeds {seed}..{seed + count - 1}", flush=True)
        try:
            result = subprocess.run(
                [binary, "--test-threads=2"], cwd=repo, env=env, text=True,
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                timeout=max(0, deadline - time.time()),
            )
        except subprocess.TimeoutExpired:
            print(f"Deadline reached during the batch starting at {seed}.", flush=True)
            return 0
        if result.returncode:
            print(result.stdout, flush=True)
            print(f"Stopped. Replay with PRESTO_FUZZ_SEED={seed} PRESTO_FUZZ_CASES={count}", flush=True)
            return result.returncode
        seed += count
        print(f"Batch passed. Next seed: {seed}", flush=True)
        time.sleep(min(args.pause, max(0, deadline - time.time())))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
