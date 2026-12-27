"""Buat paket add-on: contoh .csaddon, server MCP (.zip), dan pemasang sekali klik Claude Desktop (.mcpb). Pakai: python tools/addon.py KELUARAN"""
import json, os, pathlib, re, subprocess, sys, zipfile

akar = pathlib.Path(__file__).resolve().parent.parent; keluar = pathlib.Path(sys.argv[1]).resolve(); mcp = akar / "addons/mcp"; keluar.mkdir(parents=True, exist_ok=True)
env = {**os.environ, "RUSTFLAGS": f"--remap-path-prefix={pathlib.Path.home()}=~ --remap-path-prefix={akar}=canvasstudio"}
subprocess.run(["cargo", "build", "--release", "--locked", "--target-dir", str(akar / "target/mcp")], cwd=mcp, env=env, check=True)
exe = akar / "target/mcp/release/canvasstudio-mcp.exe"; lisensi = akar / "target/mcp/THIRD-PARTY-LICENSES.txt"
subprocess.run([sys.executable, str(akar / "tools/lisensi.py"), str(lisensi), "CanvasStudio MCP"], cwd=mcp, check=True)

man = json.loads((mcp / "manifest.json").read_text("utf8")); versi = re.search(r'(?m)^version = "(.+?)"', (mcp / "Cargo.toml").read_text("utf8"))[1]
assert man["version"] == versi, "versi manifest.json dan Cargo.toml berbeda"

def paket(nama, isi):
    with zipfile.ZipFile(keluar / nama, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for ke, dari in isi: z.write(dari, ke)
    print(f"{nama}: {(keluar / nama).stat().st_size / 1024:.0f} KB")

teks = [("LICENSE.txt", akar / "LICENSE"), ("THIRD-PARTY-LICENSES.txt", lisensi)]
paket("canvasstudio-mcp.zip", [("canvasstudio-mcp.exe", exe), ("README.md", mcp / "README.md")] + teks)
paket("canvasstudio.mcpb", [("manifest.json", mcp / "manifest.json"), ("icon.png", akar / "assets/icon.png"), ("server/canvasstudio-mcp.exe", exe)] + teks)
for d in sorted((akar / "addons").iterdir()):
    if (d / "addon.json").exists(): paket(f"{d.name}.csaddon", [(f.relative_to(d).as_posix(), f) for f in sorted(d.rglob("*")) if f.is_file()])
