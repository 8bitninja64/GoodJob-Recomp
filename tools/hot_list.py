"""Merge host RIP sample dumps into a hot-function list for `kirikae build --hot`.

usage: hot_list.py <out.hot> <dump>...

Each dump line is `<host address> <count> <function start>` for samples that
landed in recompiled guest code; the guest address is taken from the
function's `kirikae_g_<addr>` symbol (resolved by the sampler). Output: guest
function addresses, hottest first. Addresses only: no game code or data.
"""
import collections
import sys


def main() -> int:
    out, dumps = sys.argv[1], sys.argv[2:]
    if not dumps:
        sys.exit(__doc__)
    counts = collections.Counter()
    for path in dumps:
        for line in open(path):
            parts = line.split()
            if len(parts) == 4:
                counts[int(parts[3], 16)] += int(parts[1])
    with open(out, "w", newline="\n") as f:
        f.write("# Good Job! guest functions hottest first (floor 9 \"Gather the Executives\",\n")
        f.write("# main, render and job threads), for `kirikae build --hot`. Made by tools/hot_list.py.\n")
        for addr, _ in counts.most_common():
            f.write(f"{addr:x}\n")
    print(f"{len(counts)} functions -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
