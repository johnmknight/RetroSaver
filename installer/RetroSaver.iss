; RetroSaver's Windows installer (Inno Setup 6). Build it with
;   powershell -File scripts\make-installer.ps1
; which builds the screensavers first and passes the version from Cargo.toml.
;
; WHERE THINGS GO, AND WHY
;   - The .scr files into System32 ({sys}; a 64-bit install, so the real
;     System32): Windows' Screen Saver Settings lists only the screensavers
;     there (and whichever one is selected), so anywhere else they vanish
;     from the list. That is why the installer needs administrator rights.
;   - Their data and audio into C:\ProgramData\RetroSaver ({commonappdata}),
;     where the screensavers look for them (src/sound.rs, `locate`):
;     shared by every user, and not redirected for packaged apps.
;   - The licences and README into Program Files\RetroSaver, beside the
;     uninstaller.
; Uninstalling removes all three. It does not change which screensaver is
; selected; if a RetroSaver one was, Windows simply finds it gone.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#define Root ".."

[Setup]
AppId={{6E0F2C3A-7B1D-4C55-9A2E-52C7A0B4D911}
AppName=RetroSaver
AppVersion={#AppVersion}
AppVerName=RetroSaver {#AppVersion}
AppPublisher=John M. Knight
AppPublisherURL=https://github.com/johnmknight/RetroSaver
AppSupportURL=https://github.com/johnmknight/RetroSaver/issues
AppUpdatesURL=https://github.com/johnmknight/RetroSaver/releases
DefaultDirName={commonpf}\RetroSaver
; Show the Welcome page. Inno Setup 6 hides it unless told otherwise, and it
; is the only page that says what is about to be installed (WelcomeLabel2
; below lists the screensavers).
DisableWelcomePage=no
DisableDirPage=yes
DisableProgramGroupPage=yes
LicenseFile={#Root}\LICENSE
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#Root}\installer\Output
OutputBaseFilename=RetroSaver-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName=RetroSaver screensavers
UninstallDisplayIcon={sys}\RetroSaverLunarOrbit.scr

[Messages]
WelcomeLabel2=This will install six screensavers on your computer:%n%n  Skyline%n  Flying Orions%n  Storm%n  Gotham Skyline%n  Lunar Orbit%n  Retro PC Christmas%n%nAfterwards they are listed in Windows' Screen Saver Settings.

[Tasks]
Name: "uselunar"; Description: "Use &Lunar Orbit as my screensaver"; Flags: unchecked

[Files]
; The screensavers.
Source: "{#Root}\dist\*.scr"; DestDir: "{sys}"; Flags: ignoreversion
; Their data and audio (everything else scripts\build.ps1 puts in dist).
Source: "{#Root}\dist\*.bin"; DestDir: "{commonappdata}\RetroSaver"; Flags: ignoreversion
Source: "{#Root}\dist\*.mp3"; DestDir: "{commonappdata}\RetroSaver"; Flags: ignoreversion
; What the user is entitled to know.
Source: "{#Root}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"
Source: "{#Root}\THIRD-PARTY-LICENSES.md"; DestDir: "{app}"; DestName: "THIRD-PARTY-LICENSES.txt"
Source: "{#Root}\README.md"; DestDir: "{app}"; DestName: "README.txt"

[Run]
; "Use Lunar Orbit": the same setting Screen Saver Settings writes, made as
; the user who started setup (`runasoriginaluser`), not as the administrator
; whose rights it runs with: when a standard user installs with someone
; else's administrator account, it must be theirs that changes.
Filename: "{sys}\reg.exe"; Parameters: "add ""HKCU\Control Panel\Desktop"" /v SCRNSAVE.EXE /t REG_SZ /d ""{sys}\RetroSaverLunarOrbit.scr"" /f"; Flags: runasoriginaluser runhidden waituntilterminated; Tasks: uselunar
Filename: "{sys}\reg.exe"; Parameters: "add ""HKCU\Control Panel\Desktop"" /v ScreenSaveActive /t REG_SZ /d 1 /f"; Flags: runasoriginaluser runhidden waituntilterminated; Tasks: uselunar
Filename: "{sys}\control.exe"; Parameters: "desk.cpl,,@screensaver"; Description: "Open Screen Saver Settings"; Flags: postinstall nowait skipifsilent unchecked

[UninstallDelete]
Type: filesandordirs; Name: "{commonappdata}\RetroSaver"
