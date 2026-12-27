# Buat installer dan zip portabel di target\paket. Butuh Python dan Inno Setup 6.
$ErrorActionPreference = 'Stop'
$akar = Split-Path $PSScriptRoot; Set-Location $akar
$versi = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(.+?)"').Groups[1].Value
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 tidak ditemukan.' }

# Folder pribadi pembuat paket tidak boleh ikut tertulis di dalam exe
$lama = $env:RUSTFLAGS
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~ --remap-path-prefix=$akar=canvasstudio"
try { cargo build --release --locked --target-dir target\rilis; if ($LASTEXITCODE) { throw 'Build gagal.' } } finally { $env:RUSTFLAGS = $lama }

$keluar = "$akar\target\paket"; $isi = "$keluar\CanvasStudio-$versi"
if (Test-Path $keluar) { Remove-Item $keluar -Recurse -Force }
New-Item -ItemType Directory $isi | Out-Null
Copy-Item target\rilis\release\canvasstudio.exe "$isi\CanvasStudio.exe"
Copy-Item LICENSE "$isi\LICENSE.txt"
python tools\lisensi.py "$isi\THIRD-PARTY-LICENSES.txt"; if ($LASTEXITCODE) { throw 'Daftar lisensi gagal dibuat.' }
Compress-Archive $isi "$keluar\CanvasStudio-$versi-portable.zip"
& $iscc /Qp "/DVersi=$versi" "/DIsi=$isi" "/DKeluar=$keluar" tools\pemasang.iss; if ($LASTEXITCODE) { throw 'Installer gagal dibuat.' }
python tools\addon.py $keluar; if ($LASTEXITCODE) { throw 'Paket add-on gagal dibuat.' }
Get-ChildItem $keluar -File | ForEach-Object { '{0}  {1}  {2:N1} MB' -f (Get-FileHash $_.FullName).Hash, $_.Name, ($_.Length / 1MB) }
