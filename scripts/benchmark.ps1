# Sample an already-running recorder process. No synthetic capture or encoder claims.
param(
    [Parameter(Mandatory=$true)][int]$RecorderPid,
    [ValidateRange(2,3600)][int]$Seconds = 30,
    [string]$Output = 'screen-studio-benchmark.csv'
)
$ErrorActionPreference = 'Stop'
if (Test-Path -LiteralPath $Output) { throw "Refusing to overwrite $Output" }
$p = Get-Process -Id $RecorderPid
$logical = [Environment]::ProcessorCount
$clock = [Diagnostics.Stopwatch]::StartNew()
$lastTime = $clock.Elapsed.TotalSeconds
$lastCpu = $p.TotalProcessorTime.TotalSeconds
$rows = @()
for ($i=0; $i -lt $Seconds; $i++) {
    Start-Sleep -Seconds 1
    $p.Refresh()
    if ($p.HasExited) { break }
    $now = $clock.Elapsed.TotalSeconds
    $cpu = $p.TotalProcessorTime.TotalSeconds
    $rows += [pscustomobject]@{
        ElapsedSeconds = [Math]::Round($now,3)
        CPUPercentOfSystem = [Math]::Round(100*($cpu-$lastCpu)/($now-$lastTime)/$logical,2)
        WorkingSetMiB = [Math]::Round($p.WorkingSet64/1MB,2)
        PrivateMemoryMiB = [Math]::Round($p.PrivateMemorySize64/1MB,2)
    }
    $lastTime = $now; $lastCpu = $cpu
}
if ($rows.Count -eq 0) { throw 'No samples collected' }
$rows | Export-Csv -LiteralPath $Output -NoTypeInformation -NoClobber
$rows | Measure-Object -Property CPUPercentOfSystem,WorkingSetMiB,PrivateMemoryMiB -Average -Maximum
Write-Host "Saved $Output. GPU encoder utilization and dropped frames require separate measurement."
