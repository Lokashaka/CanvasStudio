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
ShowLanguageDialog=yes
; Bahasa pertama di daftar (Inggris) selalu jadi bawaan
LanguageDetectionMethod=none
UsePreviousLanguage=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "id"; MessagesFile: "compiler:Default.isl"

[LangOptions]
id.LanguageName=Bahasa Indonesia
id.LanguageID=$0421

[CustomMessages]
en.Desktop=Create a desktop shortcut
id.Desktop=Buat pintasan di desktop
en.Asosiasi=Open .cstudio files with CanvasStudio
id.Asosiasi=Buka file .cstudio dengan CanvasStudio
en.Jalankan=Open CanvasStudio
id.Jalankan=Buka CanvasStudio

[Messages]
en.LicenseLabel3=CanvasStudio is free to use and modify, but not to sell. Accept the license to continue.
en.ConfirmUninstall=Remove %1 from this computer? Your drawings and settings will be kept.
id.SetupAppTitle=Pemasangan
id.SetupWindowTitle=Pemasangan %1
id.UninstallAppTitle=Hapus aplikasi
id.UninstallAppFullTitle=Hapus %1
id.ExitSetupTitle=Batalkan pemasangan
id.ExitSetupMessage=Pemasangan belum selesai. Jika keluar sekarang, aplikasi tidak akan terpasang.%n%nKeluar?
id.ButtonBack=< &Kembali
id.ButtonNext=&Lanjut >
id.ButtonInstall=&Pasang
id.ButtonCancel=Batal
id.ButtonYes=&Ya
id.ButtonNo=&Tidak
id.ButtonFinish=&Selesai
id.ButtonBrowse=&Pilih...
id.ButtonWizardBrowse=&Pilih...
id.ClickNext=Klik Lanjut untuk meneruskan, atau Batal untuk keluar.
id.WizardLicense=Lisensi
id.LicenseLabel=Baca lisensi berikut sebelum melanjutkan.
id.LicenseLabel3=CanvasStudio gratis dan boleh dikembangkan, tetapi dilarang dijual. Setujui lisensi berikut untuk melanjutkan.
id.LicenseAccepted=Saya &setuju
id.LicenseNotAccepted=Saya &tidak setuju
id.WizardSelectDir=Pilih folder
id.SelectDirDesc=Di mana [name] akan dipasang?
id.SelectDirLabel3=[name] akan dipasang di folder berikut.
id.SelectDirBrowseLabel=Klik Lanjut untuk meneruskan, atau Pilih untuk memakai folder lain.
id.DiskSpaceMBLabel=Butuh ruang kosong sedikitnya [mb] MB.
id.DirExistsTitle=Folder sudah ada
id.DirExists=Folder ini sudah ada:%n%n%1%n%nTetap pasang di sana?
id.WizardSelectTasks=Pilihan tambahan
id.SelectTasksDesc=Apa lagi yang perlu disiapkan?
id.SelectTasksLabel2=Pilih yang diinginkan, lalu klik Lanjut.
id.WizardReady=Siap dipasang
id.ReadyLabel1=[name] siap dipasang di komputer ini.
id.ReadyLabel2a=Klik Pasang untuk mulai, atau Kembali untuk mengubah pilihan.
id.ReadyLabel2b=Klik Pasang untuk mulai.
id.ReadyMemoDir=Folder:
id.ReadyMemoTasks=Pilihan tambahan:
id.WizardPreparing=Menyiapkan
id.PreparingDesc=Menyiapkan pemasangan [name].
id.ApplicationsFound=Aplikasi berikut memakai file yang perlu diperbarui. Simpan gambarmu dulu, lalu tutup aplikasinya.
id.ApplicationsFound2=Aplikasi berikut memakai file yang perlu diperbarui. Simpan gambarmu dulu, lalu tutup aplikasinya.
id.CloseApplications=Tutup aplikasi secara &otomatis
id.DontCloseApplications=&Jangan tutup aplikasi
id.WizardInstalling=Memasang
id.InstallingLabel=Tunggu sebentar, [name] sedang dipasang.
id.FinishedHeadingLabel=[name] sudah terpasang
id.FinishedLabelNoIcons=[name] sudah terpasang di komputer ini.
id.FinishedLabel=[name] sudah terpasang. Buka lewat menu Start.
id.ClickFinish=Klik Selesai untuk menutup.
id.StatusClosingApplications=Menutup aplikasi...
id.StatusCreateDirs=Membuat folder...
id.StatusExtractFiles=Menyalin file...
id.StatusCreateIcons=Membuat pintasan...
id.StatusCreateRegistryEntries=Mendaftarkan aplikasi...
id.StatusSavingUninstall=Menyimpan data penghapusan...
id.StatusRunProgram=Menyelesaikan...
id.ConfirmUninstall=Hapus %1 dari komputer ini? Gambar dan pengaturanmu tidak ikut dihapus.
id.UninstallStatusLabel=Tunggu sebentar, %1 sedang dihapus.
id.UninstalledAll=%1 sudah dihapus.
id.WizardUninstalling=Menghapus
id.StatusUninstalling=Menghapus %1...

[Tasks]
Name: desktop; Description: "{cm:Desktop}"
Name: asosiasi; Description: "{cm:Asosiasi}"

[Files]
Source: "{#Isi}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Nama}"; Filename: "{app}\CanvasStudio.exe"
Name: "{autodesktop}\{#Nama}"; Filename: "{app}\CanvasStudio.exe"; Tasks: desktop

[Registry]
Root: HKA; Subkey: "Software\Classes\.cstudio\OpenWithProgids"; ValueType: string; ValueName: "CanvasStudio.Dokumen"; ValueData: ""; Flags: uninsdeletevalue; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\.cstudio"; ValueType: string; ValueData: "CanvasStudio.Dokumen"; Flags: uninsdeletevalue; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\CanvasStudio.Dokumen"; ValueType: string; ValueData: "CanvasStudio drawing"; Flags: uninsdeletekey; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\CanvasStudio.Dokumen\DefaultIcon"; ValueType: string; ValueData: "{app}\CanvasStudio.exe,0"; Tasks: asosiasi
Root: HKA; Subkey: "Software\Classes\CanvasStudio.Dokumen\shell\open\command"; ValueType: string; ValueData: """{app}\CanvasStudio.exe"" ""%1"""; Tasks: asosiasi

[Run]
Filename: "{app}\CanvasStudio.exe"; Description: "{cm:Jalankan}"; Flags: nowait postinstall skipifsilent
