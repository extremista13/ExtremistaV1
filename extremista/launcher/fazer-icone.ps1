# Desenha o icone do launcher ("TGA" em degrade rosa/laranja sobre roxo) e grava icone.ico + icone.png.
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase
$dir = Split-Path $MyInvocation.MyCommand.Path
[xml]$x = @'
<Grid xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" Width="256" Height="256">
  <Border CornerRadius="56">
    <Border.Background>
      <LinearGradientBrush StartPoint="0,0" EndPoint="1,1">
        <GradientStop Color="#FF3B1466" Offset="0"/>
        <GradientStop Color="#FF160A2E" Offset="1"/>
      </LinearGradientBrush>
    </Border.Background>
  </Border>
  <Border CornerRadius="56" BorderThickness="6">
    <Border.BorderBrush>
      <LinearGradientBrush StartPoint="0,0" EndPoint="1,1">
        <GradientStop Color="#FFFF3D7F" Offset="0"/>
        <GradientStop Color="#FFFF8A3D" Offset="1"/>
      </LinearGradientBrush>
    </Border.BorderBrush>
  </Border>
  <TextBlock Text="TGA" FontFamily="Segoe UI" FontWeight="Black" FontSize="104" HorizontalAlignment="Center" VerticalAlignment="Center" Margin="0,-14,0,0">
    <TextBlock.Foreground>
      <LinearGradientBrush StartPoint="0,0" EndPoint="1,1">
        <GradientStop Color="#FFFFB3D1" Offset="0"/>
        <GradientStop Color="#FFFF3D7F" Offset="0.45"/>
        <GradientStop Color="#FFFF8A3D" Offset="1"/>
      </LinearGradientBrush>
    </TextBlock.Foreground>
    <TextBlock.Effect><DropShadowEffect Color="#FFFF3D7F" BlurRadius="24" ShadowDepth="0" Opacity="0.9"/></TextBlock.Effect>
  </TextBlock>
</Grid>
'@
$g = [Windows.Markup.XamlReader]::Load((New-Object System.Xml.XmlNodeReader $x))
$g.Measure([Windows.Size]::new(256,256)); $g.Arrange([Windows.Rect]::new(0,0,256,256)); $g.UpdateLayout()
$pngs = @()
foreach ($s in 256, 128, 64, 48, 32, 16) {
  $rtb = New-Object Windows.Media.Imaging.RenderTargetBitmap $s, $s, (96*$s/256), (96*$s/256), ([Windows.Media.PixelFormats]::Pbgra32)
  $rtb.Render($g)
  $enc = New-Object Windows.Media.Imaging.PngBitmapEncoder; $enc.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($rtb))
  $ms = New-Object IO.MemoryStream; $enc.Save($ms); $pngs += ,@($s, $ms.ToArray())
  if ($s -eq 256) { [IO.File]::WriteAllBytes("$dir\icone.png", $ms.ToArray()) }
}
# .ico com imagens PNG dentro (Windows Vista+)
$f = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $f
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$pngs.Count)
$off = 6 + 16 * $pngs.Count
foreach ($p in $pngs) { $s = $p[0]; $b = $p[1]
  $w.Write([byte]($s % 256)); $w.Write([byte]($s % 256)); $w.Write([byte]0); $w.Write([byte]0)
  $w.Write([uint16]1); $w.Write([uint16]32); $w.Write([uint32]$b.Length); $w.Write([uint32]$off); $off += $b.Length }
foreach ($p in $pngs) { $w.Write($p[1]) }
$w.Flush(); [IO.File]::WriteAllBytes("$dir\icone.ico", $f.ToArray())
"icone.ico: $((Get-Item "$dir\icone.ico").Length) bytes"
