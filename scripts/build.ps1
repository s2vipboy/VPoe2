# Kiểm, test, build VPoe2 và ghi báo cáo để dán cho AI bất kỳ.
#   powershell -ExecutionPolicy Bypass -File scripts\build.ps1              kiểm + test + build giao diện
#   ... scripts\build.ps1 -Exe          thêm bước tạo target\release\poe2-overlay.exe
#   ... scripts\build.ps1 -Installer    thêm bộ cài NSIS (không chạy bộ cài)
#   ... scripts\build.ps1 -Release      bộ cài để phát công khai: bỏ dữ liệu PoE2DB, kèm file SHA-256
# Báo cáo: target\build-report.md. Log đầy đủ từng bước: target\build-logs\.
param([switch]$Exe, [switch]$Installer, [switch]$Release)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$root = Split-Path $PSScriptRoot -Parent
$ov = Join-Path $root 'apps\overlay'
$logs = Join-Path $root 'target\build-logs'
$report = Join-Path $root 'target\build-report.md'
New-Item -ItemType Directory -Force $logs | Out-Null
if ($Release) { $Installer = $true; $env:VPOE2_RELEASE = '1' } else { Remove-Item Env:VPOE2_RELEASE -ErrorAction SilentlyContinue }
$results = New-Object System.Collections.ArrayList

function Invoke-Step($Name, $Dir, $Command) {
    $log = Join-Path $logs "$Name.log"
    Write-Host ('{0,-14}' -f $Name) -NoNewline
    $sw = [Diagnostics.Stopwatch]::StartNew()
    Push-Location $Dir
    # cmd gộp stderr: PowerShell 5 bọc stderr của chương trình ngoài thành lỗi giả.
    cmd /d /c "chcp 65001 >nul & $Command > `"$log`" 2>&1"
    $code = $LASTEXITCODE
    Pop-Location
    $sec = [math]::Round($sw.Elapsed.TotalSeconds, 1)
    if ($code -eq 0) { Write-Host "OK    $sec s" -ForegroundColor Green } else { Write-Host "LỖI   $sec s (mã $code)" -ForegroundColor Red }
    [void]$results.Add([pscustomobject]@{ name = $Name; command = $Command; dir = $Dir; code = $code; sec = $sec; log = $log })
    return $code
}

$doctor = "powershell -NoProfile -ExecutionPolicy Bypass -File `"$PSScriptRoot\doctor.ps1`""
[void](Invoke-Step 'doctor' $root $doctor)
# Giao diện trước: crate Tauri cần thư mục dist lúc biên dịch.
$ui = Invoke-Step 'ui-build' $ov 'npm run build'
[void](Invoke-Step 'ui-test' $ov 'npm run test:ui')
$t = Invoke-Step 'rust-test' $root 'cargo test --workspace'
[void](Invoke-Step 'clippy' $root 'cargo clippy --workspace --all-targets -- -D warnings')
if ($ui -eq 0 -and $t -eq 0) {
    if ($Installer) { [void](Invoke-Step 'installer' $ov 'npx tauri build --bundles nsis') }
    elseif ($Exe) { [void](Invoke-Step 'exe' $ov 'npx tauri build --no-bundle') }
}

$bad = @($results | Where-Object { $_.code -ne 0 })
if ($Release -and -not $bad.Count) {
    $ver = (Get-Content (Join-Path $ov 'src-tauri\tauri.conf.json') -Raw -Encoding UTF8 | ConvertFrom-Json).version
    $setup = Join-Path $root "target\release\bundle\nsis\VPoe2_${ver}_x64-setup.exe"
    $hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
    [IO.File]::WriteAllText("$setup.sha256", "$hash  $(Split-Path $setup -Leaf)`n")
    Write-Host "`
Bộ cài: $setup`nSHA-256: $hash"
}
$md = New-Object System.Collections.ArrayList
[void]$md.Add('# Báo cáo build VPoe2')
[void]$md.Add('')
[void]$md.Add("Lúc $(Get-Date -Format 'yyyy-MM-dd HH:mm') · commit $(git -C $root rev-parse --short HEAD) · $(@(git -C $root status --porcelain).Count) file chưa commit")
[void]$md.Add('')
[void]$md.Add($(if ($bad.Count) { "**$($bad.Count) bước lỗi:** $(($bad | ForEach-Object { $_.name }) -join ', ')" } else { '**Tất cả bước đều đạt.**' }))
[void]$md.Add('')
[void]$md.Add('| Bước | Kết quả | Giây | Lệnh |')
[void]$md.Add('|---|---|---|---|')
foreach ($r in $results) {
    $cmdText = if ($r.name -eq 'doctor') { 'scripts\doctor.ps1' } else { $r.command }
    [void]$md.Add("| $($r.name) | $(if ($r.code -eq 0) { 'đạt' } else { "lỗi (mã $($r.code))" }) | $($r.sec) | ``$cmdText`` |")
}
$redact = { param($s) $s -replace [regex]::Escape($env:USERPROFILE), '%USERPROFILE%' -replace '\x1b\[[0-9;]*m', '' }
foreach ($r in $bad) {
    $text = @(Get-Content $r.log -Encoding UTF8 | ForEach-Object { & $redact $_ })
    $key = @($text | Select-String -Pattern '^error|error\[|error TS|FAILED|panicked|^FAIL|not ok|LỖI|Error:' | ForEach-Object { $_.Line } | Select-Object -Unique -First 25)
    [void]$md.Add(''); [void]$md.Add("## $($r.name)")
    if ($key.Count) { [void]$md.Add(''); [void]$md.Add('Dòng lỗi:'); [void]$md.Add('```text'); [void]$md.AddRange($key); [void]$md.Add('```') }
    [void]$md.Add(''); [void]$md.Add('60 dòng cuối:'); [void]$md.Add('```text')
    [void]$md.AddRange(@($text | Select-Object -Last 60)); [void]$md.Add('```')
}
if ($bad.Count) {
    [void]$md.Add(''); [void]$md.Add('## Việc cho AI đọc báo cáo này')
    [void]$md.Add('Đọc `AGENTS.md` và `docs/dev/BUILD-ERRORS.md`, tìm nguyên nhân gốc của lỗi đầu tiên, sửa ít nhất có thể, rồi chạy lại `scripts\build.ps1`.')
    [void]$md.Add('Không tắt test, không thêm `allow` để che cảnh báo, không đổi toolchain hay phiên bản gói nếu chưa hỏi.')
}
[IO.File]::WriteAllLines($report, [string[]]$md, (New-Object Text.UTF8Encoding $false))
Write-Host "`nBáo cáo: $report"
exit ([int]($bad.Count -gt 0))
