#Requires -Version 5.1
$ErrorActionPreference = 'Stop'

$Repo = 'harikahono/pink'
$AppId = 'io.github.harikahono.Pink'
$Asset = 'pink-windows-x86_64.exe'
$TaskXmlAsset = 'io.github.harikahono.Pink.task.xml'
$IconAsset = 'pink-256.png'
$TaskName = 'Pink'
$InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\Pink'
$Exe = Join-Path $InstallDir 'pink.exe'
$Icon = Join-Path $InstallDir 'pink.png'
$Shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Pink.lnk'
$AumidKey = "HKCU:\Software\Classes\AppUserModelId\$AppId"
$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("pink-install-" + [guid]::NewGuid().ToString('N'))

function Die([string]$Message) {
    Write-Error "pink: $Message"
    exit 1
}

function Set-ShortcutAumid([string]$LnkPath, [string]$Aumid) {
    if (-not ('PinkShortcutAumid' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class PinkShortcutAumid {
    [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IPropertyStore {
        int GetCount(out uint c);
        int GetAt(uint i, out PROPERTYKEY k);
        int GetValue(ref PROPERTYKEY k, out PROPVARIANT v);
        int SetValue(ref PROPERTYKEY k, ref PROPVARIANT v);
        int Commit();
    }
    [StructLayout(LayoutKind.Sequential)]
    struct PROPERTYKEY { public Guid fmtid; public uint pid; }
    [StructLayout(LayoutKind.Sequential)]
    struct PROPVARIANT { public ushort vt; public ushort w1; public ushort w2; public ushort w3; public IntPtr p; public int i1; public int i2; }
    [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = false)]
    static extern void SHGetPropertyStoreFromParsingName(string path, IntPtr ctx, int flags, ref Guid riid, out IPropertyStore store);
    public static void Set(string lnkPath, string aumid) {
        Guid iid = new Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99");
        IPropertyStore store;
        SHGetPropertyStoreFromParsingName(lnkPath, IntPtr.Zero, 2, ref iid, out store);
        PROPERTYKEY key = new PROPERTYKEY();
        key.fmtid = new Guid("9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3");
        key.pid = 5;
        PROPVARIANT pv = new PROPVARIANT();
        pv.vt = 31;
        pv.p = Marshal.StringToCoTaskMemUni(aumid);
        try {
            store.SetValue(ref key, ref pv);
            store.Commit();
        } finally {
            Marshal.FreeCoTaskMem(pv.p);
            Marshal.ReleaseComObject(store);
        }
    }
}
'@
    }
    [PinkShortcutAumid]::Set($LnkPath, $Aumid)
}

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') {
        Die "unsupported architecture '$($env:PROCESSOR_ARCHITECTURE)' (supported: x86_64)"
    }

    if ($env:PINK_RELEASE_BASE) {
        $Base = $env:PINK_RELEASE_BASE.TrimEnd('/')
    } else {
        $Api = "https://api.github.com/repos/$Repo/releases/latest"
        $Release = Invoke-RestMethod -Uri $Api -Headers @{ 'User-Agent' = 'pink-install' }
        $Tag = $Release.tag_name
        if (-not $Tag) { Die 'cannot resolve the latest release; check your network or the repo URL' }
        $Base = "https://github.com/$Repo/releases/download/$Tag"
    }
    Write-Host "pink: installing (x86_64)"

    New-Item -ItemType Directory -Path $Tmp -Force | Out-Null
    $Files = @($Asset, $TaskXmlAsset, $IconAsset, 'SHA256SUMS')
    foreach ($Name in $Files) {
        $Dest = Join-Path $Tmp $Name
        try {
            Invoke-WebRequest -Uri "$Base/$Name" -OutFile $Dest -UseBasicParsing
        } catch {
            Die "download failed: $Name"
        }
    }

    $Sums = Get-Content -Path (Join-Path $Tmp 'SHA256SUMS')
    foreach ($Name in @($Asset, $TaskXmlAsset, $IconAsset)) {
        $Line = $Sums | Where-Object { $_ -match ("\s" + [regex]::Escape($Name) + "\s*$") } | Select-Object -First 1
        if (-not $Line) { Die "checksum missing for $Name" }
        $Expected = ($Line.Trim() -split '\s+')[0].ToLowerInvariant()
        $Actual = (Get-FileHash -Path (Join-Path $Tmp $Name) -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($Actual -ne $Expected) { Die "checksum verification failed: $Name" }
    }

    if (Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue) {
        Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
    }
    Get-Process -Name pink -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 300

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item -Path (Join-Path $Tmp $Asset) -Destination $Exe -Force
    Copy-Item -Path (Join-Path $Tmp $IconAsset) -Destination $Icon -Force

    $UserPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $Parts = @()
    if ($UserPath) { $Parts = $UserPath -split ';' | Where-Object { $_ } }
    if ($Parts -notcontains $InstallDir) {
        $Parts += $InstallDir
        [Environment]::SetEnvironmentVariable('Path', ($Parts -join ';'), 'User')
    }

    New-Item -ItemType Directory -Path (Split-Path $Shortcut -Parent) -Force | Out-Null
    $Shell = New-Object -ComObject WScript.Shell
    $Link = $Shell.CreateShortcut($Shortcut)
    $Link.TargetPath = $Exe
    $Link.Arguments = 'open'
    $Link.WorkingDirectory = $InstallDir
    $Link.Description = 'Pink QR page'
    $Link.Save()
    Set-ShortcutAumid -LnkPath $Shortcut -Aumid $AppId

    New-Item -Path $AumidKey -Force | Out-Null
    New-ItemProperty -Path $AumidKey -Name DisplayName -Value 'Pink' -PropertyType ExpandString -Force | Out-Null
    New-ItemProperty -Path $AumidKey -Name IconUri -Value $Icon -PropertyType ExpandString -Force | Out-Null

    $Sid = [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    $Xml = Get-Content -Raw -Path (Join-Path $Tmp $TaskXmlAsset)
    $Xml = $Xml.Replace('{{USER_SID}}', $Sid)
    $Xml = $Xml.Replace('{{EXE}}', [System.Security.SecurityElement]::Escape($Exe))
    Register-ScheduledTask -TaskName $TaskName -Xml $Xml -Force | Out-Null
    Start-ScheduledTask -TaskName $TaskName

    Write-Host 'pink: installed. Run `pink open` or the Pink Start Menu shortcut to show the QR code.'
    Write-Host "pink: logs: $(Join-Path $env:LOCALAPPDATA 'Pink\pink.log')"
    Write-Host 'pink: allow Pink on Private networks if Windows Firewall prompts on first run.'
} finally {
    Remove-Item -Path $Tmp -Recurse -Force -ErrorAction SilentlyContinue
}
