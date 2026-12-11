# tigr-humanize tests.
#   powershell -ExecutionPolicy Bypass -File tests\run_tests.ps1 [-Daomai PATH]
param([string]$Daomai = "daomai")
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $here
$out = Join-Path ([IO.Path]::GetTempPath()) "tigr-humanize-tests"
New-Item -ItemType Directory -Force $out | Out-Null
# format_edges.tg is not run: it needs the reference table made by reference_sizes.py.
$failed = $false
foreach ($t in @("smoke_test", "test_floatfmt")) {
    $exe = Join-Path $out "$t.exe"
    & $Daomai build (Join-Path $here "$t.tg") -o $exe --path $root
    if ($LASTEXITCODE -ne 0) { $failed = $true; continue }
    if ($t -eq "test_floatfmt") { & $exe $here } else { & $exe }
    if ($LASTEXITCODE -ne 0) { $failed = $true }
}
if ($failed) { Write-Host "RESULT: FAIL"; exit 1 }
Write-Host "RESULT: PASS"