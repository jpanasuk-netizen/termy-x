# Termy XL is no longer a separate program. This forwards to the one installer.
# The app is termy.exe: it launches as Termy, and the side buttons open
# Termy X and dock Ignition.
& (Join-Path $PSScriptRoot "install-unified.ps1") @args
