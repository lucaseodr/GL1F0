# Capture per-process raw Windows counters. No changes to playback or system settings.
# CPU uses all logical processors. GPU shows the highest per-engine mean.
# RAM and private memory are resident bytes (MiB). Raw samples go to target/<Label>.json.
param([Parameter(Mandatory)][ValidatePattern('^[a-z0-9-]+$')][string]$Label,
      [ValidateRange(3,600)][int]$Seconds=25,
      [switch]$Nvidia)
$ErrorActionPreference='Stop'
$cores=[Environment]::ProcessorCount
$clock=[Diagnostics.Stopwatch]::StartNew()
$rows = [Collections.Generic.List[object]]::new()
$path=Join-Path $PSScriptRoot '..\target'
New-Item -ItemType Directory -Path $path -Force | Out-Null
if ($Nvidia) {
    $smi=(Get-Command nvidia-smi.exe -ErrorAction Stop).Source
    $board=Join-Path $path "$Label-board.csv"
    'sample,index,gpu_pct,decoder_pct,clock_mhz,power_w' | Set-Content -LiteralPath $board
}
$clock.Restart()
for ($i=0;$i -le $Seconds;$i++) {
    $wait=$i*1000-$clock.ElapsedMilliseconds
    if ($wait -gt 0) { Start-Sleep -Milliseconds $wait }
    $procs=Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "Name LIKE 'GL1F0%' OR Name LIKE 'Glifo%' OR Name LIKE 'wallpaper%' OR Name LIKE 'webwallpaper%' OR Name LIKE 'ui32%' OR Name='dwm'"
    $ids=($procs.IDProcess -join '|')
    $engines=Get-CimInstance Win32_PerfRawData_GPUPerformanceCounters_GPUEngine | Where-Object Name -Match "^pid_($ids)_"
    $mem=Get-CimInstance Win32_PerfRawData_GPUPerformanceCounters_GPUProcessMemory | Where-Object Name -Match "^pid_($ids)_"
    if ($Nvidia) {
        # Whole adapter, including DWM and unrelated applications. Keep separate from PID totals.
        $readings=& $smi --query-gpu=index,utilization.gpu,utilization.decoder,clocks.gr,power.draw --format=csv,noheader,nounits
        if ($LASTEXITCODE) { throw 'nvidia-smi falhou' }
        foreach ($reading in $readings) {
            "$i,$reading" | Add-Content -LiteralPath $board
        }
    }
    foreach($p in $procs) {
        $matchId="pid_$($p.IDProcess)_*"
        $gpu=@($engines | Where-Object Name -Like $matchId)
        $vram=@($mem | Where-Object Name -Like $matchId)
        $counters=@{}
        foreach($g in $gpu) { $counters[($g.Name -replace '^pid_\d+_','')]=[long]$g.RunningTime }
        $rows.Add([pscustomobject]@{
            sample=$i; cores=$cores; name=$p.Name; id=$p.IDProcess
            time=[long]$p.Timestamp_Sys100NS; cpu=[long]$p.PercentProcessorTime
            working=[long]$p.WorkingSet; private=[long]$p.WorkingSetPrivate
            gpuTime=if($gpu.Count){[long]$gpu[0].Timestamp_Sys100NS}else{0}
            gpu=$counters; hasGpuMemory=($vram.Count -gt 0)
            dedicated=[long]($vram | Measure-Object DedicatedUsage -Sum).Sum
            shared=[long]($vram | Measure-Object SharedUsage -Sum).Sum
        })
    }
}
$rows | ConvertTo-Json -Depth 4 -Compress | Set-Content -LiteralPath (Join-Path $path "$Label.json") -Encoding utf8
$rows | Group-Object id | ForEach-Object {
    $a=$_.Group[0]; $b=$_.Group[-1]
    if($b.time -le $a.time){return}
    $peak=0; $engine='-'; $comparable=$false
    foreach($key in $b.gpu.Keys) {
        if($a.gpu.ContainsKey($key) -and $b.gpuTime -gt $a.gpuTime) {
            $comparable=$true
            $use=100.0*($b.gpu[$key]-$a.gpu[$key])/($b.gpuTime-$a.gpuTime)
            if ($use -gt $peak){$peak=$use;$engine=$key.Split('_')[-1]}
        }
    }
    [pscustomobject]@{Name=$a.name; Id=$a.id; Sec=[math]::Round(($b.time-$a.time)/1e7,2)
        CPU=[math]::Round(100.0*($b.cpu-$a.cpu)/($b.time-$a.time)/$cores,3)
        GPU=if($comparable){[math]::Round($peak,3)}else{'n/a'}
        Engine=$engine
        RAM=[math]::Round(($_.Group | Measure-Object working -Average).Average/1MB,2)
        PrivateMiB=[math]::Round(($_.Group | Measure-Object private -Average).Average/1MB,2)
        VRAM=if($b.hasGpuMemory){[math]::Round(($_.Group | Measure-Object dedicated -Average).Average/1MB,2)}else{'n/a'}
    }
} | Format-Table -AutoSize | Out-String -Width 180
