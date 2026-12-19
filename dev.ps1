# Use the project-local toolchain when present, or Cargo from PATH.
$localCargo = Join-Path $PSScriptRoot '.tools\cargo'
if (Test-Path "$localCargo\bin\cargo.exe") {
    $env:CARGO_HOME = $localCargo
    $env:RUSTUP_HOME = Join-Path $PSScriptRoot '.tools\rustup'
    $env:Path = "$localCargo\bin;$env:Path"
}
cargo @args
exit $LASTEXITCODE
