# Kiểm máy trước khi build VPoe2. Chạy: powershell -ExecutionPolicy Bypass -File scripts\doctor.ps1 [-Json]
# Chỉ đọc, không sửa gì. Mã thoát 1 nếu có mục FAIL.
param([switch]$Json)
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$root = Split-Path $PSScriptRoot -Parent
$ov = Join-Path $root 'apps\overlay'
$rows = New-Object System.Collections.ArrayList

function Add-Row($Name, $Level, $Detail, $Fix) {
    [void]$rows.Add([pscustomobject]@{ level = $Level; name = $Name; detail = "$Detail"; fix = "$Fix" })
}
function Test-Tool($Name, $Cmd, $Arguments, $Fix) {
    $c = Get-Command $Cmd
    if (-not $c) { Add-Row $Name 'FAIL' 'không thấy trong PATH' $Fix; return $null }
    return (& $c.Source $Arguments | Out-String).Trim()
}

# Công cụ
$rustFix = 'Cài rustup (https://rustup.rs), rồi: rustup default stable-x86_64-pc-windows-gnu'
$v = Test-Tool 'Rust' 'rustc' @('-vV') $rustFix
if ($v) {
    $ver = [regex]::Match($v, 'rustc (\S+)').Groups[1].Value
    $hostName = [regex]::Match($v, 'host: (\S+)').Groups[1].Value
    if ($hostName -like '*windows-gnu') { Add-Row 'Rust' 'OK' "$ver, $hostName" '' }
    else { Add-Row 'Rust' 'WARN' "$ver, $hostName (dự án dùng GNU)" 'rustup default stable-x86_64-pc-windows-gnu' }
}
$gnuFix = 'winget install BrechtSanders.WinLibs.POSIX.UCRT, rồi mở terminal mới'
foreach ($t in 'gcc', 'windres') {
    if (Get-Command $t) { Add-Row $t 'OK' (Get-Command $t).Source '' } else { Add-Row $t 'FAIL' 'không thấy trong PATH' $gnuFix }
}
$v = Test-Tool 'Node' 'node' @('-v') 'Cài Node 24 LTS (https://nodejs.org)'
if ($v) {
    if ([version]$v.TrimStart('v') -ge [version]'22.18.0') { Add-Row 'Node' 'OK' $v '' }
    else { Add-Row 'Node' 'FAIL' "$v (cần >= 22.18 để chạy test .ts)" 'Cài Node 24 LTS' }
}
if (Test-Path "$ov\node_modules\@tauri-apps\cli") { Add-Row 'node_modules' 'OK' '' '' }
else { Add-Row 'node_modules' 'FAIL' 'chưa cài gói' 'cd apps\overlay; npm ci' }

$wv = foreach ($k in 'HKLM:\SOFTWARE\WOW6432Node', 'HKLM:\SOFTWARE', 'HKCU:\Software') {
    (Get-ItemProperty "$k\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}").pv
}
$wv = $wv | Where-Object { $_ } | Select-Object -First 1
if ($wv) { Add-Row 'WebView2' 'OK' $wv '' }
else { Add-Row 'WebView2' 'FAIL' 'chưa cài' 'Cài Evergreen Runtime: https://developer.microsoft.com/microsoft-edge/webview2/' }

$pob = Join-Path $env:LOCALAPPDATA 'pob4agents2\bin\pob2.exe'
if (Test-Path $pob) { Add-Row 'pob2' 'OK' $pob '' }
else { Add-Row 'pob2' 'WARN' 'không thấy: app vẫn chạy, nhưng không tính được DPS/EHP' 'Cài theo https://github.com/Path-of-Agents/pob4agents' }

# Dữ liệu sinh ra trên máy, không nằm trong git
$data = @(
    @('Cây passive', 'public\tree\tree.json', 'node scripts\fetch-tree.mjs', 'FAIL'),
    @('Cây atlas', 'public\atlas-tree\atlas.json', 'npm run gen:atlas', 'WARN'),
    @('Dữ liệu Trial', 'public\atlas\trials.json', 'npm run gen:trials', 'WARN'),
    @('Bố cục vùng', 'public\zones', 'npm run copy:zones', 'WARN')
)
foreach ($d in $data) {
    if (Test-Path "$ov\$($d[1])") { Add-Row $d[0] 'OK' $d[1] '' }
    else { Add-Row $d[0] $d[3] "thiếu apps\overlay\$($d[1])" "cd apps\overlay; $($d[2])" }
}
if (Test-Path "$ov\dist\index.html") { Add-Row 'dist' 'OK' '' '' }
else { Add-Row 'dist' 'WARN' 'chưa có giao diện đã build (cargo cần thư mục này)' 'cd apps\overlay; npm run build' }

# Thứ hay chặn build
$exe = Join-Path $root 'target\release\poe2-overlay.exe'
$run = Get-Process -Name 'poe2-overlay' | Select-Object -First 1
if ($run) { Add-Row 'Exe đang chạy' 'WARN' "PID $($run.Id): build exe sẽ báo Access is denied" 'Thoát VPoe2 từ khay hệ thống rồi build lại' }
else { Add-Row 'Exe đang chạy' 'OK' 'không' '' }
$dev = Get-NetTCPConnection -LocalPort 1420 -State Listen | Select-Object -First 1
if ($dev) { Add-Row 'Cổng 1420' 'WARN' "PID $($dev.OwningProcess) đang dùng" 'Tắt dev server cũ nếu cần chạy npx vite' }
$free = [math]::Round((Get-PSDrive ($root.Substring(0, 1))).Free / 1GB, 1)
if ($free -lt 8) { Add-Row 'Ổ đĩa' 'WARN' "còn $free GB (target\ cần vài GB)" 'Dọn ổ đĩa' } else { Add-Row 'Ổ đĩa' 'OK' "còn $free GB" '' }
$bom = Get-ChildItem "$ov\src", "$ov\src-tauri\src", "$root\builds" -Recurse -File -Include *.json, *.vue, *.ts, *.rs | Where-Object {
    $fs = [IO.File]::OpenRead($_.FullName); $b = New-Object byte[] 3; [void]$fs.Read($b, 0, 3); $fs.Close()
    $b[0] -eq 0xEF -and $b[1] -eq 0xBB -and $b[2] -eq 0xBF
}
if ($bom) { Add-Row 'BOM trong mã nguồn' 'WARN' (($bom | Select-Object -First 5 | ForEach-Object { $_.FullName.Substring($root.Length + 1) }) -join ', ') 'Lưu lại bằng UTF-8 không BOM' }
else { Add-Row 'BOM trong mã nguồn' 'OK' 'không có' '' }

$failed = @($rows | Where-Object { $_.level -eq 'FAIL' }).Count
if ($Json) { $rows | ConvertTo-Json }
else {
    foreach ($r in $rows) {
        $color = @{ OK = 'Green'; WARN = 'Yellow'; FAIL = 'Red' }[$r.level]
        Write-Host ('{0,-5}' -f $r.level) -ForegroundColor $color -NoNewline
        Write-Host ('{0,-20} {1}' -f $r.name, $r.detail)
        if ($r.fix) { Write-Host "      -> $($r.fix)" -ForegroundColor DarkGray }
    }
    if ($failed) { Write-Host "`n$failed mục phải sửa trước khi build." -ForegroundColor Red } else { Write-Host "`nMáy đủ điều kiện build." -ForegroundColor Green }
}
exit ([int]($failed -gt 0))
