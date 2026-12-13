# Genera los iconos PNG de la PWA a partir del mismo dibujo que favicon.svg.
#
# Uso:  powershell -ExecutionPolicy Bypass -File scripts/gen-icons.ps1
#
# Requiere .NET (System.Drawing) y funciona en Windows. Los PNG se versionan
# en assets/icons para que el build no dependa de este script.
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$outDir = Join-Path $root "assets\icons"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

function Add-RoundedRect {
    param(
        [System.Drawing.Drawing2D.GraphicsPath]$Path,
        [float]$X, [float]$Y, [float]$W, [float]$H, [float]$R
    )
    $d = $R * 2
    $Path.AddArc($X, $Y, $d, $d, 180, 90)
    $Path.AddArc($X + $W - $d, $Y, $d, $d, 270, 90)
    $Path.AddArc($X + $W - $d, $Y + $H - $d, $d, $d, 0, 90)
    $Path.AddArc($X, $Y + $H - $d, $d, $d, 90, 90)
    $Path.CloseFigure()
}

function Add-BookArt {
    param([System.Drawing.Graphics]$G)

    $teal = [System.Drawing.ColorTranslator]::FromHtml("#1f6f8b")
    $paper = [System.Drawing.Color]::White
    $paperShade = [System.Drawing.ColorTranslator]::FromHtml("#eaf6f7")
    $sun = [System.Drawing.ColorTranslator]::FromHtml("#fbbf24")
    $line = [System.Drawing.ColorTranslator]::FromHtml("#bfe3ef")

    # Sol.
    $g.FillEllipse((New-Object System.Drawing.SolidBrush $sun), 322, 94, 92, 92)

    # Página izquierda.
    $left = New-Object System.Drawing.Drawing2D.GraphicsPath
    $left.StartFigure()
    $left.AddBezier(70, 208, 128, 182, 188, 182, 256, 214)
    $left.AddLine(256, 214, 256, 412)
    $left.AddBezier(256, 412, 188, 380, 128, 380, 70, 406)
    $left.CloseFigure()
    $g.FillPath((New-Object System.Drawing.SolidBrush $paper), $left)

    # Página derecha.
    $right = New-Object System.Drawing.Drawing2D.GraphicsPath
    $right.StartFigure()
    $right.AddBezier(442, 208, 384, 182, 324, 182, 256, 214)
    $right.AddLine(256, 214, 256, 412)
    $right.AddBezier(256, 412, 324, 380, 384, 380, 442, 406)
    $right.CloseFigure()
    $g.FillPath((New-Object System.Drawing.SolidBrush $paperShade), $right)

    # Lomo.
    $spine = New-Object System.Drawing.Pen $teal, 12
    $spine.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $spine.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawLine($spine, 256, 216, 256, 412)

    # Renglones.
    $pen = New-Object System.Drawing.Pen $line, 14
    $pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    foreach ($dy in 0, 42, 84) {
        $g.DrawBezier($pen, 108, (246 + $dy), 148, (232 + $dy), 186, (232 + $dy), 224, (248 + $dy))
        $g.DrawBezier($pen, 288, (248 + $dy), 326, (232 + $dy), 364, (232 + $dy), 404, (246 + $dy))
    }

    $left.Dispose(); $right.Dispose(); $spine.Dispose(); $pen.Dispose()
}

function New-Icon {
    param([int]$Size, [string]$File, [bool]$Maskable)

    $bmp = New-Object System.Drawing.Bitmap $Size, $Size
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.Clear([System.Drawing.ColorTranslator]::FromHtml("#1f6f8b"))

    $scale = $Size / 512.0
    if ($Maskable) {
        # Zona segura del 80 %: el dibujo ocupa el 70 % central.
        $artScale = $scale * 0.7
        $offset = ($Size - 512 * $artScale) / 2
        $g.TranslateTransform([float]$offset, [float]$offset)
        $g.ScaleTransform([float]$artScale, [float]$artScale)
        $bg = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml("#1f6f8b"))
        $g.FillRectangle($bg, 0, 0, 512, 512)
        $bg.Dispose()
    } else {
        # Icono normal: fondo redondeado a sangre.
        $bgPath = New-Object System.Drawing.Drawing2D.GraphicsPath
        Add-RoundedRect -Path $bgPath -X 0 -Y 0 -W 512 -H 512 -R 112
        $bg = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml("#1f6f8b"))
        $g.FillPath($bg, $bgPath)
        $bg.Dispose(); $bgPath.Dispose()
        $g.ScaleTransform([float]$scale, [float]$scale)
    }

    Add-BookArt -G $g

    $target = Join-Path $outDir $File
    $bmp.Save($target, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose()
    $bmp.Dispose()
    Write-Output ("{0}: {1} bytes" -f $File, (Get-Item $target).Length)
}

New-Icon -Size 192 -File "icon-192.png" -Maskable $false
New-Icon -Size 512 -File "icon-512.png" -Maskable $false
New-Icon -Size 512 -File "icon-maskable-512.png" -Maskable $true
