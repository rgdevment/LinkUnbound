# Installs, updates and removes TaBear for real, on a machine that is thrown away afterwards.
param(
  [Parameter(Mandatory)] [string] $Published,
  [Parameter(Mandatory)] [string] $PublishedVersion,
  [Parameter(Mandatory)] [string] $Built,
  [Parameter(Mandatory)] [string] $BuiltVersion
)

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'This removes the TaBear of whoever runs it: it only runs in CI.' }
Add-Type -AssemblyName Microsoft.VisualBasic

$windows = 'HKCU:\Software\Microsoft\Windows\CurrentVersion'
$entry = "$windows\Uninstall\LinkUnbound"
$publisher = 'HKCU:\Software\rgdevment\LinkUnbound'
$usual = Join-Path $env:LOCALAPPDATA 'Programs\LinkUnbound'
$data = Join-Path $env:USERPROFILE '.tabear'
$links = @([Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('Desktop')) |
  ForEach-Object { Join-Path $_ 'TaBear.lnk' }
$script:amiss = 0

function Say([string] $line) {
  Write-Host $line
  if ($env:GITHUB_STEP_SUMMARY) { Add-Content -Path $env:GITHUB_STEP_SUMMARY -Value "$line`n" }
}

function Want([bool] $holds, [string] $what) {
  if ($holds) { Write-Host "ok $what"; return }
  Write-Host "::error::$what"
  $script:amiss++
}

function Value([string] $key, [string] $name) {
  (Get-ItemProperty -Path $key -ErrorAction SilentlyContinue).$name
}

# WaitForExit and not -Wait, which also waits for the resident the installer leaves running.
function Start-Setup([string] $exe, [string[]] $with) {
  $running = Start-Process -FilePath $exe -ArgumentList $with -PassThru
  $null = $running.Handle
  if (-not $running.WaitForExit(180000)) {
    $running.Kill()
    throw "$exe $with did not end in three minutes"
  }
  Want ($running.ExitCode -eq 0) "$(Split-Path $exe -Leaf) $with ends well (exit $($running.ExitCode))"
}

function Stop-Ours {
  Get-Process linkunbound-shell, linkunbound-settings -ErrorAction SilentlyContinue | Stop-Process -Force
  Start-Sleep -Seconds 1
}

function Get-Home { ([string](Value $entry 'InstallLocation')).Trim('"') }

# The uninstaller runs from a copy of itself and returns at once, so its own key is what tells it is done.
function Remove-Ours([string[]] $with) {
  $from = Get-Home
  $null = Start-Process -FilePath (Join-Path $from 'uninstall.exe') -ArgumentList $with -PassThru
  $until = (Get-Date).AddMinutes(2)
  while (((Test-Path $entry) -or (Test-Path $from)) -and (Get-Date) -lt $until) { Start-Sleep -Seconds 1 }
  Start-Sleep -Seconds 8
  Want (-not (Test-Path $entry)) "uninstall.exe $with takes the entry out of Installed apps"
  Want (-not (Test-Path $from)) "uninstall.exe $with leaves no $from"
}

function Assert-Installed([string] $version, [string] $where) {
  Want ((Value $entry 'DisplayVersion') -eq $version) "Installed apps says $version (it says $(Value $entry 'DisplayVersion'))"
  Want ((Get-Home) -eq $where) "it lives in $where (it lives in $(Get-Home))"
  foreach ($one in 'linkunbound-settings.exe', 'linkunbound-shell.exe', 'uninstall.exe') {
    Want (Test-Path (Join-Path $where $one)) "$one is there"
  }
  $run = Value "$windows\Run" 'LinkUnbound'
  Want ($run -eq "`"$where\linkunbound-shell.exe`" --hushed") "it starts with Windows from there (Run says $run)"
  $shell = New-Object -ComObject WScript.Shell
  foreach ($link in $links) {
    $there = Test-Path $link
    $target = if ($there) { $shell.CreateShortcut($link).TargetPath } else { 'nothing' }
    Want ($target -eq (Join-Path $where 'linkunbound-settings.exe')) "$link opens it (it opens $target)"
  }
  $entries = Get-ChildItem "$windows\Uninstall" | Where-Object { $_.GetValue('DisplayName') -in 'TaBear', 'LinkUnbound' }
  Want (@($entries).Count -eq 1) "Installed apps shows it once (it shows $(@($entries).Count))"
}

function Write-Choices {
  Stop-Ours
  $null = New-Item -ItemType Directory -Force -Path $data
  $plain = New-Object System.Text.UTF8Encoding $false
  [IO.File]::WriteAllText((Join-Path $data 'browsers.json'), (@{
    schema_version = 2
    browsers = @(@{
      id = 'custom-kept'; name = 'Kept'; exe = 'C:\Windows\System32\notepad.exe'; profiles = @(); extra_args = @('--kept')
      private_flag = $null; icon_path = $null; custom = $true; hidden = $false
    })
  } | ConvertTo-Json -Depth 6), $plain)
  [IO.File]::WriteAllText((Join-Path $data 'rules.json'), (@{
    schema_version = 2
    rules = @(@{
      id = 'host:kept.example.org'; scope = @{ kind = 'host'; value = 'kept.example.org' }; source_app = $null
      target = @{ browser_id = 'custom-kept'; profile_id = $null }; private = $false
    })
  } | ConvertTo-Json -Depth 6), $plain)
}

function Test-Choices {
  $rules = Join-Path $data 'rules.json'
  $browsers = Join-Path $data 'browsers.json'
  if (-not ((Test-Path $rules) -and (Test-Path $browsers))) { return $false }
  $rule = (Get-Content $rules -Raw | ConvertFrom-Json).rules | Where-Object { $_.id -eq 'host:kept.example.org' }
  $browser = (Get-Content $browsers -Raw | ConvertFrom-Json).browsers | Where-Object { $_.id -eq 'custom-kept' }
  ($rule.target.browser_id -eq 'custom-kept') -and ($browser.extra_args -contains '--kept')
}

function Assert-NothingRegistered {
  foreach ($key in 'Software\Classes\LinkUnboundURL', 'Software\Classes\tabear', 'Software\Classes\linkunbound',
    'Software\Clients\StartMenuInternet\LinkUnbound', 'Software\LinkUnbound') {
    Want (-not (Test-Path "HKCU:\$key")) "HKCU\$key is gone"
  }
  Want ($null -eq (Value 'HKCU:\Software\RegisteredApplications' 'LinkUnbound')) 'Windows no longer offers it as a browser'
  Want ($null -eq (Value "$windows\Run" 'LinkUnbound')) 'it no longer starts with Windows'
  foreach ($link in $links) { Want (-not (Test-Path $link)) "$link is gone" }
}

Say "## $PublishedVersion, updated by hand and by itself"
Start-Setup $Published '/S'
Assert-Installed $PublishedVersion $usual
Write-Choices
Want (Test-Choices) 'the rule and the browser are written'
Start-Setup $Built '/S', '/UPDATE'
Assert-Installed $BuiltVersion $usual
Want (Test-Choices) 'the rule and the browser come through the update'
Start-Setup $Built '/P', '/UPDATE'
Assert-Installed $BuiltVersion $usual
Want (Test-Choices) 'and through the one the app starts by itself'

Say '## Removed without being asked to forget'
Remove-Ours '/S'
Assert-NothingRegistered
Want (Test-Choices) 'the rule and the browser stay'

Say '## Installed elsewhere, removed and installed again'
$elsewhere = Join-Path $env:SystemDrive 'Elsewhere\TaBear'
Start-Setup $Built '/S', "/D=$elsewhere"
Assert-Installed $BuiltVersion $elsewhere
Start-Setup $Built '/S', '/UPDATE'
Assert-Installed $BuiltVersion $elsewhere
Remove-Ours '/S'
Start-Setup $Built '/S'
$landed = Get-Home
Say "Removed from ``$elsewhere`` and installed again, it lands in ``$landed``."
Assert-Installed $BuiltVersion $landed

Say '## Removed, and asked to forget'
Want (Test-Choices) 'the rule and the browser are still there to forget'
Remove-Ours '/S', '/DELETEAPPDATA'
Assert-NothingRegistered
Want (-not (Test-Path $publisher)) 'HKCU\Software\rgdevment\LinkUnbound is gone'
foreach ($one in 'rules.json', 'browsers.json', 'preferences.json') {
  Want (-not (Test-Path (Join-Path $data $one))) "$one is gone"
}
$left = @(Get-ChildItem $data, (Join-Path $env:LOCALAPPDATA 'LinkUnbound') -Recurse -File -ErrorAction SilentlyContinue)
Want ($left.Count -eq 0) "no file of ours stays (these do: $($left.FullName -join ', '))"

Say '## Started from a path that reads like a flag'
# Shell hands the line over as written; Start-Process would quote the path and hide the case.
$flagged = Join-Path $env:SystemDrive 'UPDATE\Packages'
$null = New-Item -ItemType Directory -Force -Path $flagged
Copy-Item $Built (Join-Path $flagged 'setup.exe')
$line = (Join-Path $flagged 'setup.exe').Replace('\', '/') + ' /S'
$null = [Microsoft.VisualBasic.Interaction]::Shell($line, 'Hide', $true, 180000)
Assert-Installed $BuiltVersion $usual
Remove-Ours '/S', '/DELETEAPPDATA'

if ($script:amiss -gt 0) { Say "$($script:amiss) of these did not hold."; exit 1 }
Say 'All of it held.'
