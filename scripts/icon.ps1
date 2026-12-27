Add-Type -AssemblyName System.Drawing
$img = New-Object System.Drawing.Bitmap 256,256
$g = [Drawing.Graphics]::FromImage($img)
$g.SmoothingMode = 'AntiAlias'
function Draw-RoundBox($x,$y,$w,$h,$r,$color) {
    $p=New-Object System.Drawing.Drawing2D.GraphicsPath
    $d=$r*2
    $p.AddArc($x,$y,$d,$d,180,90)
    $p.AddArc(($x+$w-$d),$y,$d,$d,270,90)
    $p.AddArc(($x+$w-$d),($y+$h-$d),$d,$d,0,90)
    $p.AddArc($x,($y+$h-$d),$d,$d,90,90)
    $p.CloseFigure()
    $b=New-Object System.Drawing.SolidBrush ([Drawing.ColorTranslator]::FromHtml($color))
    $g.FillPath($b,$p)
    $p.Dispose();$b.Dispose()
}
Draw-RoundBox 8 8 240 240 60 '#122532'
Draw-RoundBox 48 149 40 50 16 '#6FE7CD'
Draw-RoundBox 108 101 40 98 16 '#39D7B5'
Draw-RoundBox 168 53 40 146 16 '#21C69E'
$stream=New-Object IO.MemoryStream
$img.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
$ico=New-Object IO.BinaryWriter ([IO.File]::Create("$pwd\assets\simlink.ico"))
$ico.Write([byte[]](0,0,1,0,1,0,0,0,0,0,1,0,32,0))
$ico.Write([int]$stream.Length);$ico.Write([int]22);$ico.Write($stream.ToArray())
$ico.Dispose();$stream.Dispose();$g.Dispose();$img.Dispose()
