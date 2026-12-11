# The list of screensavers, shared by the other scripts (dot-source it).
#
#   key     what you pass as -Saver
#   Bin     the Cargo binary name (target\release\<Bin>.exe)
#   Scr     the .scr file name. Windows shows this, minus the extension, in
#           the Screen Saver Settings list.
#   Extras  files that must sit beside the .scr at run time (paths relative
#           to the repository root). Used for audio and data, which are too
#           large to compile into the program.
#
# TO ADD A SCREENSAVER: add one row here.

$Savers = [ordered]@{
    skyline = @{
        Bin    = 'retrosaver-skyline'
        Scr    = 'RetroSaverSkyline.scr'
        Extras = @('assets\skyline\NYC-Soundscape-5min.mp3')
    }
    orions  = @{
        Bin    = 'retrosaver-orions'
        Scr    = 'RetroSaverFlyingOrions.scr'
        Extras = @('assets\orion\rcs-thruster.mp3')
    }
    storm   = @{
        Bin    = 'retrosaver-storm'
        Scr    = 'RetroSaverStorm.scr'
        Extras = @('assets\storm\storm.mp3')
    }
    gotham  = @{
        Bin    = 'retrosaver-gotham'
        Scr    = 'RetroSaverGothamSkyline.scr'
        Extras = @()
    }
    # The extras here are not audio but data, too large to compile in: NASA
    # elevation (25.8 MB) and photo imagery (12.9 MB), and the lander's
    # pre-rendered picture (1.3 MB) and live 3D model (7.7 MB). They are found and installed exactly
    # the same way.
    lunar   = @{
        Bin    = 'retrosaver-lunar'
        Scr    = 'RetroSaverLunarOrbit.scr'
        Extras = @('assets\lunar\lola_strip_2240x5760_i16.bin', 'assets\lunar\wac_strip_2240x5760_u8.bin', 'assets\lunar\lander_frames.bin', 'assets\lunar\lander_mesh.bin')
    }
    # Drawn entirely by its own code: nothing to ship beside it.
    xmas    = @{
        Bin    = 'retrosaver-xmas'
        Scr    = 'RetroSaverRetroPCChristmas.scr'
        Extras = @()
    }
}

function Get-Saver([string]$name) {
    if (-not $Savers.Contains($name)) {
        throw "Unknown screensaver '$name'. Choose one of: $($Savers.Keys -join ', ')"
    }
    $Savers[$name]
}
