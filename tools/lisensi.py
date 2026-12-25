"""Kumpulkan teks lisensi semua pustaka yang ikut di dalam exe. Pakai: python tools/lisensi.py KELUARAN.txt"""
import collections, json, pathlib, re, subprocess, sys

TARGET = "x86_64-pc-windows-gnu"
run = lambda *a: subprocess.run(a, check=True, capture_output=True, text=True, encoding="utf8").stdout
tree = {tuple(l.split()[:2]) for l in run("cargo", "tree", "--locked", "-e", "normal", "--target", TARGET, "--prefix", "none", "-f", "{p}").splitlines() if l.strip()}
meta = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET))
NAMA = re.compile(r"(licen[sc]e|copying|copyright|notice|unlicense|ofl|ufl)", re.I)

def baca(p): return p.read_text("utf8", "replace").replace("\r\n", "\n").strip()

teks, tanpa, daftar = collections.OrderedDict(), [], []
for p in sorted(meta["packages"], key=lambda p: p["name"]):
    if not p["source"] or (p["name"], "v" + p["version"]) not in tree: continue
    label = f"{p['name']} {p['version']}"; root = pathlib.Path(p["manifest_path"]).parent
    daftar.append(f"{label}  |  {p['license'] or 'lihat teks'}  |  {p['repository'] or ''}")
    f = [x for x in root.rglob("*") if x.is_file() and x.suffix.lower() not in (".rs", ".html", ".toml", ".json") and NAMA.search(x.name)]
    if p["name"] == "epaint_default_fonts": f += [x for x in (root / "fonts").glob("*.txt") if x not in f]
    for x in f: teks.setdefault(baca(x), []).append(f"{label} ({x.relative_to(root).as_posix()})")
    if not f: tanpa.append((label, p["license"], ", ".join(p["authors"])))

sysroot = pathlib.Path(run("rustc", "--print", "sysroot").strip()); rust = sysroot / "share/doc/rust/licenses"
for n in ("MIT", "Apache-2.0"):
    for x in rust.glob(n + ".txt"): teks.setdefault(baca(x), []).append("Pustaka standar Rust")
msys = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else "C:/msys64/ucrt64/share/licenses")
for d, n in (("crt", "COPYING.MinGW-w64-runtime.txt"), ("winpthreads", "COPYING"), ("gcc-libs", "COPYING.RUNTIME"), ("gcc-libs", "COPYING3")):
    teks.setdefault(baca(msys / d / n), []).append(f"Runtime mingw-w64 dan GCC ({d}/{n})")

out = ["CanvasStudio memakai pustaka pihak ketiga berikut. Tiap pustaka tetap memakai lisensinya sendiri;", "larangan menjual pada lisensi CanvasStudio tidak berlaku untuk pustaka ini.", ""] + daftar
if tanpa: out += ["", "Paket berikut tidak menyertakan file lisensi. Lisensinya sesuai yang tertulis, dengan teks standar di bawah:"] + [f"- {a}: {b}. {c}" for a, b, c in tanpa]
for t, who in teks.items(): out += ["", "=" * 78, "Berlaku untuk: " + "; ".join(who), "=" * 78, "", t]
pathlib.Path(sys.argv[1]).write_text("\n".join(out) + "\n", "utf8", newline="\r\n")
print(f"{len(daftar)} pustaka, {len(teks)} teks lisensi, {len(tanpa)} tanpa file:", *[f"{a} [{b}]" for a, b, _ in tanpa])
