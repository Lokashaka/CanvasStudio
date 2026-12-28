"""Paket MSIX untuk Microsoft Store: python tools/toko.py. Store yang menandatangani, jadi hasilnya sengaja tanpa tanda tangan.

Butuh Pillow dan makepri/makeappx dari Windows SDK, atau paket NuGet Microsoft.Windows.SDK.BuildTools lewat variabel SDK_TOOLS.
Coba di komputer sendiri (Developer Mode): Add-AppxPackage -Register target\\toko\\isi\\AppxManifest.xml
"""
import os, re, shutil, subprocess, sys
from pathlib import Path
from PIL import Image

AKAR = Path(__file__).resolve().parent.parent
KELUAR = AKAR / "target" / "toko"; ISI = KELUAR / "isi"; ASET = ISI / "Assets"
VERSI = re.search(r'^version = "(.+?)"', (AKAR / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
# Dari Partner Center > Product identity. Bukan rahasia: ikut tertulis di setiap paket.
NAMA, PENERBIT, TAMPIL = "Lokashaka.CanvasStudiobyLokashaka", "CN=07BDCE1C-A643-43EA-9662-AD978F8ED2BF", "CanvasStudio by Lokashaka"
TENTANG = "Digital drawing app with layers, 26 brushes, pen pressure, and PSD support."
UNGU = (0x45, 0x38, 0xF5, 255)

MANIFES = f"""<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10" xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10" xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities" IgnorableNamespaces="uap rescap">
  <Identity Name="{NAMA}" Publisher="{PENERBIT}" Version="{VERSI}.0" ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>{TAMPIL}</DisplayName>
    <PublisherDisplayName>Lokashaka</PublisherDisplayName>
    <Logo>Assets\\StoreLogo.png</Logo>
    <Description>{TENTANG}</Description>
  </Properties>
  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0" /></Dependencies>
  <Resources><Resource Language="en-us" /><Resource Language="id-id" /></Resources>
  <Applications>
    <Application Id="CanvasStudio" Executable="CanvasStudio.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="{TAMPIL}" Description="{TENTANG}" BackgroundColor="transparent" Square150x150Logo="Assets\\Square150x150Logo.png" Square44x44Logo="Assets\\Square44x44Logo.png">
        <uap:DefaultTile ShortName="CanvasStudio" Square71x71Logo="Assets\\Square71x71Logo.png" Wide310x150Logo="Assets\\Wide310x150Logo.png" Square310x310Logo="Assets\\Square310x310Logo.png" />
      </uap:VisualElements>
      <Extensions>
        <uap:Extension Category="windows.fileTypeAssociation">
          <uap:FileTypeAssociation Name="cstudio">
            <uap:DisplayName>CanvasStudio drawing</uap:DisplayName>
            <uap:Logo>Assets\\Square44x44Logo.png</uap:Logo>
            <uap:SupportedFileTypes><uap:FileType>.cstudio</uap:FileType></uap:SupportedFileTypes>
          </uap:FileTypeAssociation>
        </uap:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Capabilities><rescap:Capability Name="runFullTrust" /><DeviceCapability Name="microphone" /></Capabilities>
</Package>
"""


def alat(nama):
    akar = [Path(p) for p in (os.environ.get("SDK_TOOLS"), r"C:\Program Files (x86)\Windows Kits\10\bin") if p]
    ada = sorted((p for a in akar if a.exists() for p in a.rglob(nama) if "x64" in p.parts), reverse=True)
    return str(ada[0]) if ada else sys.exit(f"{nama} tidak ditemukan. Pasang Windows SDK atau isi SDK_TOOLS.")


def gambar():
    ASET.mkdir(parents=True); ikon = Image.open(AKAR / "assets" / "icon.png").convert("RGBA")
    for n, w, h in [("StoreLogo", 50, 50), ("Square44x44Logo", 44, 44), ("Square71x71Logo", 71, 71), ("Square150x150Logo", 150, 150), ("Wide310x150Logo", 310, 150), ("Square310x310Logo", 310, 310)]:
        for s in (100, 125, 150, 200, 400):
            if w == 310 and s == 400: continue  # Windows memakai ukuran 200; tanpa ini paket muat di batas unggah 10 MB
            im = petak(ikon, round(w * s / 100), round(h * s / 100), n in ("StoreLogo", "Square44x44Logo")); im.save(ASET / f"{n}.scale-{s}.png", optimize=True)
    for s in (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256):
        for akhiran in ("", "_altform-unplated", "_altform-lightunplated"): ikon.resize((s, s), Image.LANCZOS).save(ASET / f"Square44x44Logo.targetsize-{s}{akhiran}.png", optimize=True)


def petak(ikon, w, h, bulat):
    """Ikon bersudut bulat apa adanya, atau petak ungu penuh dengan logo di tengah."""
    if bulat: return ikon.resize((w, h), Image.LANCZOS)
    s = round(min(w, h) * 0.8); im = Image.new("RGBA", (w, h), UNGU); im.alpha_composite(ikon.resize((s, s), Image.LANCZOS), ((w - s) // 2, (h - s) // 2)); return im


def main():
    env = dict(os.environ, RUSTFLAGS=f"--remap-path-prefix={Path.home()}=~ --remap-path-prefix={AKAR}=canvasstudio")
    subprocess.run(["cargo", "build", "--release", "--locked", "--target-dir", "target/store", "--config", 'profile.release.lto="fat"', "--config", "profile.release.codegen-units=1"], cwd=AKAR, env=env, check=True)
    if KELUAR.exists(): shutil.rmtree(KELUAR)
    gambar(); shutil.copy(AKAR / "target/store/release/canvasstudio.exe", ISI / "CanvasStudio.exe"); shutil.copy(AKAR / "LICENSE", ISI / "LICENSE.txt")
    subprocess.run([sys.executable, "tools/lisensi.py", str(ISI / "THIRD-PARTY-LICENSES.txt")], cwd=AKAR, check=True)
    (ISI / "AppxManifest.xml").write_text(MANIFES, encoding="utf-8")
    pri, atur = alat("makepri.exe"), KELUAR / "pri.xml"
    subprocess.run([pri, "createconfig", "/cf", atur, "/dq", "en-US", "/o"], check=True, stdout=subprocess.DEVNULL)
    atur.write_text(re.sub(r"<packaging>.*?</packaging>", "", atur.read_text(encoding="utf-8"), flags=re.S), encoding="utf-8")  # semua ukuran ikon dalam satu paket
    subprocess.run([pri, "new", "/pr", ISI, "/cf", atur, "/mn", ISI / "AppxManifest.xml", "/of", ISI / "resources.pri", "/o"], check=True, stdout=subprocess.DEVNULL)
    msix = KELUAR / f"CanvasStudio-{VERSI}.msix"
    subprocess.run([alat("makeappx.exe"), "pack", "/d", ISI, "/p", msix, "/o"], check=True, stdout=subprocess.DEVNULL)
    print(msix, msix.stat().st_size)


main()
