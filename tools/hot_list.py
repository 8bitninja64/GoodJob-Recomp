"""Merge host RIP sample dumps into a hot-function list for `kirikae build --hot`.

usage: hot_list.py [--add] <out.hot> <dump>...

--add keeps the functions already in <out.hot> first and appends the new ones.

Each dump line is `<host address> <count> <function start>` for samples that
landed in recompiled guest code; the guest address is taken from the
function's `kirikae_g_<addr>` symbol (resolved by the sampler). Output: guest
function addresses, hottest first. Addresses only: no game code or data.
"""
import collections
import sys


def main() -> int:
    args = sys.argv[1:]
    add = args[:1] == ["--add"]
    if add:
        args = args[1:]
    if len(args) < 2:
        sys.exit(__doc__)
    out, dumps = args[0], args[1:]
    kept = [int(line, 16) for line in open(out) if line.strip() and not line.startswith("#")] if add else []
    counts = collections.Counter()
    for path in dumps:
        for line in open(path):
            parts = line.split()
            if len(parts) == 4:
                counts[int(parts[3], 16)] += int(parts[1])
    with open(out, "w", newline="\n") as f:
        f.write("# Good Job! guest functions hottest first (levels 9-1, 4-2 and 7-C;\n")
        f.write("# main, render and job threads), for `kirikae build --hot`. Made by tools/hot_list.py.\n")
        seen = set(kept)
        order = kept + [addr for addr, _ in counts.most_common() if addr not in seen]
        for addr in order:
            f.write(f"{addr:x}\n")
    print(f"{len(order)} functions -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
