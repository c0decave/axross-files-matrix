"""No crate that sends data off the machine (security/telemetry-denylist.txt)
in Cargo.lock - every package of every feature and platform, the `vr`
feature's too. Exit 1 naming each one found.

    python3 -I scripts/no_telemetry.py [Cargo.lock] [denylist]
"""

import fnmatch
import pathlib
import re
import sys


def main() -> int:
    root = pathlib.Path(__file__).resolve().parent.parent
    lock = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "Cargo.lock"
    deny = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else root / "security" / "telemetry-denylist.txt"
    patterns = [
        line.strip()
        for line in deny.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]
    names = sorted(set(re.findall(r'^name = "([^"]+)"$', lock.read_text(encoding="utf-8"), re.M)))
    if not names or not patterns:
        print(f"no_telemetry: nothing read ({len(names)} crates, {len(patterns)} patterns)")
        return 1
    # (crates.io takes a name in any case, and `-` and `_` as one: so does
    # this - sentry_x and Sentry-X match sentry-*; review 12, L-5)
    def norm(s: str) -> str:
        return s.lower().replace("_", "-")

    found = [(n, p) for n in names for p in patterns if fnmatch.fnmatchcase(norm(n), norm(p))]
    for n, p in found:
        print(f"::error::{n}: a crate that sends data off the machine ({p} in {deny.name})")
    if found:
        return 1
    print(f"no_telemetry: {len(names)} crates in {lock.name}, none of {len(patterns)} patterns")
    return 0


if __name__ == "__main__":
    sys.exit(main())
