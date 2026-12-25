; Installer Windows. Dijalankan oleh tools\paket.ps1
#define Nama "CanvasStudio"
[Setup]
AppId={{B0C6F1D4-6C0E-4F0B-9B7E-6B1D2E5A7C31}
AppName={#Nama}
AppVersion={#Versi}
AppVerName={#Nama} {#Versi}
AppPublisher=Lokashaka
AppPublisherURL=https://github.com/Lokashaka/CanvasStudio
VersionInfoVersion={#Versi}
DefaultDirName={autopf}\{#Nama}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
LicenseFile={#Isi}\LICENSE.txt
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\CanvasStudio.exe
OutputDir={#Keluar}
OutputBaseFilename={#Nama}-{#Versi}-Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes
ShowLanguageDialog=no

[Messages]
SetupAppTitle=Pemasangan
SetupWindowTitle=Pemasangan %1
UninstallAppTitle=Hapus aplikasi
UninstallAppFullTitle=Hapus %1
ExitSetupTitle=Batalkan pemasangan
ExitSetupMessage=Pemasangan belum selesai. Jika keluar sekarang, aplikasi tidak akan terpasang.%n%nKeluar?
ButtonBack=< &Kembali
ButtonNext=&Lanjut >
ButtonInstall=&Pasang
ButtonCancel=Batal
ButtonYes=&Ya
ButtonNo=&Tidak
ButtonFinish=&Selesai
ButtonBrowse=&Pilih...
ButtonWizardBrowse=&Pilih...
ClickNext=Klik Lanjut untuk meneruskan, atau Batal untuk keluar.
WizardLicense=Lisensi
LicenseLabel=Baca lisensi berikut sebelum melanjutkan.
LicenseLabel3=CanvasStudio gratis dan boleh dikembangkan, tetapi dilarang dijual. Setujui lisensi berikut untuk melanjutkan.
LicenseAccepted=Saya &setuju
LicenseNotAccepted=Saya &tidak setuju
WizardSelectDir=Pilih folder
SelectDirDesc=Di mana [name] akan dipasang?
SelectDirLabel3=[name] akan dipasang di folder berikut.
SelectDirBrowseLabel=Klik Lanjut untuk meneruskan, atau Pilih untuk memakai folder lain.
DiskSpaceMBLabel=Butuh ruang kosong sedikitnya [mb] MB.
DirExistsTitle=Folder sudah ada
DirExists=Folder ini sudah ada:%n%n%1%n%nTetap pasang di sana?
WizardSelectTasks=Pilihan tambahan
SelectTasksDesc=Apa lagi yang perlu disiapkan?
SelectTasksLabel2=Pilih yang diinginkan, lalu klik Lanjut.
WizardReady=Siap dipasang
ReadyLabel1=[name] siap dipasang di komputer ini.
ReadyLabel2a=Klik Pasang untuk mulai, atau Kembali untuk mengubah pilihan.
ReadyLabel2b=Klik Pasang untuk mulai.
ReadyMemoDir=Folder:
ReadyMemoTasks=Pilihan tambahan:
WizardPreparing=Menyiapkan
PreparingDesc=Menyiapkan pemasangan [name].
ApplicationsFound=Aplikasi berikut memakai file yang perlu diperbarui. Simpan gambarmu dulu, lalu tutup aplikasinya.
ApplicationsFound2=Aplikasi berikut memakai file yang perlu diperbarui. Simpan gambarmu dulu, lalu tutup aplikasinya.
CloseApplications=Tutup aplikasi secara &otomatis
DontCloseApplications=&Jangan tutup aplikasi
WizardInstalling=Memasang
InstallingLabel=Tunggu sebentar, [name] sedang dipasang.
FinishedHeadingLabel=[name] sudah terpasang
FinishedLabelNoIcons=[name] sudah terpasang di komputer ini.
FinishedLabel=[name] sudah terpasang. Buka lewat menu Start.
ClickFinish=Klik Selesai untuk menutup.
StatusClosingApplications=Menutup aplikasi...
StatusCreateDirs=Membuat folder...
StatusExtractFiles=Menyalin file...
StatusCreateIcons=Membuat pintasan...
StatusCreateRegistryEntries=Mendaftarkan aplikasi...
StatusSavingUninstall=Menyimpan data penghapusan...
StatusRunProgram=Menyelesaikan...
ConfirmUninstall=Hapus %1 dari komputer ini? Gambar dan pengaturanmu tidak ikut dihapus.
UninstallStatusLabel=Tunggu sebentar, %1 sedang dihapus.
UninstalledAll=%1 sudah dihapus.
WizardUninstalling=Menghapus
StatusUninstalling=Menghapus %1...

[Tasks]
Name: desktop; Description: "Buat pintasan di desktop"
Name: asosiasi; Description: "Buka file .cstudio dengan CanvasStudio"

[Files]
Source: "{#Isi}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Nama}"; Filename: "{app}\CanvasStudio.exe"
Name: "{autodesktop}\{#Nama}"; Filename: "{app}\CanvasStudio.exe"; Tasks: desktop

[Registry]
Root: HKA; Subkey: "Software\Classes\.cstudio\OpenWithProgids"; ValueType: string; ValueName: "CanvasStudio.Dokumen"; ValueData: ""; Flags: uninsdeletevalue; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\.cstudio"; ValueType: string; ValueData: "CanvasStudio.Dokumen"; Flags: uninsdeletevalue; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\CanvasStudio.Dokumen"; ValueType: string; ValueData: "Gambar CanvasStudio"; Flags: uninsdeletekey; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\CanvasStudio.Dokumen\DefaultIcon"; ValueType: string; ValueData: "{app}\CanvasStudio.exe,0"; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\CanvasStudio.Dokumen\shell\open\command"; ValueType: string; ValueData: """{app}\CanvasStudio.exe"" ""%1"""; Tasks: asosiasi

[Run]
Filename: "{app}\CanvasStudio.exe"; Description: "Buka CanvasStudio"; Flags: nowait postinstall skipifsilent
