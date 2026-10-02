<#
.SYNOPSIS
    Headless screenshot harness for Planet Trader.

.DESCRIPTION
    Thin wrapper around the shared macroquad-toolkit capture script. Builds the
    debug exe and drives it through the env-var capture hook
    (PLANET_TRADER_CAPTURE_*) provided by macroquad_toolkit::capture in
    src/main.rs. The default scene captures gameplay; pass -Scenes title,
    tutorial, or planet_gallery to capture other verification states. Add the
    _large suffix (for example, acquisition_large) to capture the same scene
    with Large text. Width and height default to 1920x1080. Fullscreen uses the
    monitor framebuffer and can override the requested dimensions.

.EXAMPLE
    ./scripts/capture_ui.ps1
    ./scripts/capture_ui.ps1 -WindowWidth 1920 -WindowHeight 1080 -Fullscreen
#>
param(
    [string[]]$Scenes = @("gameplay"),
    [int]$Frames = 150,
    [string]$OutputDir = "docs\verification",
    [int]$WindowWidth = 1920,
    [int]$WindowHeight = 1080,
    [switch]$Fullscreen,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$gameDir = Split-Path -Parent $PSScriptRoot
$shared = Join-Path (Split-Path -Parent $gameDir) "macroquad-toolkit\scripts\capture_ui.ps1"

& $shared -GameDir $gameDir -Prefix "PLANET_TRADER" -Scenes $Scenes -Frames $Frames -WindowWidth $WindowWidth -WindowHeight $WindowHeight -Fullscreen:$Fullscreen -OutputDir $OutputDir -SkipBuild:$SkipBuild
