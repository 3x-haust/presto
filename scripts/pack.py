"""Deterministic archives: sorted entries, fixed time (SOURCE_DATE_EPOCH), fixed permissions.

pack.py zip OUT DIR [--drop-manifest-key]
"""

import json
import os
import sys
import time
import zipfile


def main() -> None:
    kind, out, src = sys.argv[1], sys.argv[2], sys.argv[3]
    drop_key = "--drop-manifest-key" in sys.argv[4:]
    if kind != "zip":
        sys.exit(f"unknown archive kind {kind}")
    epoch = int(os.environ.get("SOURCE_DATE_EPOCH", "315532800"))
    stamp = time.gmtime(max(epoch, 315532800))[:6]
    files = []
    for base, dirs, names in os.walk(src):
        dirs.sort()
        for n in sorted(names):
            if n == ".DS_Store":
                continue
            files.append(os.path.join(base, n))
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for f in files:
            rel = os.path.relpath(f, src)
            data = open(f, "rb").read()
            if drop_key and rel == "manifest.json":
                m = json.loads(data)
                m.pop("key", None)
                data = (json.dumps(m, indent=2) + "\n").encode()
            info = zipfile.ZipInfo(rel, stamp)
            info.compress_type = zipfile.ZIP_DEFLATED
            mode = 0o755 if os.access(f, os.X_OK) else 0o644
            info.external_attr = (0o100000 | mode) << 16
            info.create_system = 3
            z.writestr(info, data)
    print(f"wrote {out} ({len(files)} files)")


if __name__ == "__main__":
    main()
