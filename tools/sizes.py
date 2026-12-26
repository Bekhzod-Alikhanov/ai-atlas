"""Transfer size of the built site, compressed the way a CDN would do it."""
import gzip, pathlib, sys

root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "target/site")
total = 0
for p in sorted(root.rglob("*")):
    if p.is_file():
        raw = p.read_bytes()
        packed = len(gzip.compress(raw, 9))
        total += packed
        print(f"{p.relative_to(root).as_posix():55} {len(raw)/1024:9.1f} KB   gzip {packed/1024:8.1f} KB")
print(f"{'all files':55} {'':12}   gzip {total/1024:8.1f} KB")
