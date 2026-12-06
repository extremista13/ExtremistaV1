# Launcher do ExtremistaV1 (Build: Extremista V1). Janela 740x470 no meio da tela. Aberto por abrir-launcher.vbs.
# Caminhos em ..\config.ps1. Fundo opcional: coloque uma imagem fundo.jpg nesta pasta (sem ela, fundo em degrade).
# "Comecar em": Inicio (seus saves) ou Save Casa Jason (capitulo 1, pasta de dados separada).
# -Foto <png>: so desenha a janela num arquivo (para conferir o visual) e sai.
param([string]$Foto)
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase

. "$PSScriptRoot\..\config.ps1"
$logs    = Join-Path $env:LOCALAPPDATA 'revictory\logs'
$jogar   = Join-Path $PSScriptRoot '..\jogar-extremista.ps1'
$raiz    = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path

$xamlTexto = @'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
        xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
        Title="GTA 6" Icon="file:///PASTA_DO_LAUNCHER/icone.ico" Width="740" Height="470" WindowStyle="None" AllowsTransparency="True"
        Background="Transparent" WindowStartupLocation="CenterScreen" ResizeMode="NoResize" FontFamily="Segoe UI">
  <Window.Resources>
    <Style x:Key="Jogar" TargetType="Button">
      <Setter Property="Foreground" Value="White"/>
      <Setter Property="FontSize" Value="28"/>
      <Setter Property="FontWeight" Value="Black"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="Button">
            <Border x:Name="b" CornerRadius="30">
              <Border.Background>
                <LinearGradientBrush StartPoint="0,0" EndPoint="1,1">
                  <GradientStop Color="#FFFF3D7F" Offset="0"/>
                  <GradientStop Color="#FFFF8A3D" Offset="1"/>
                </LinearGradientBrush>
              </Border.Background>
              <Border.Effect><DropShadowEffect Color="#FFFF4F8B" BlurRadius="28" ShadowDepth="0" Opacity="0.85"/></Border.Effect>
              <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsMouseOver" Value="True">
                <Setter TargetName="b" Property="RenderTransform"><Setter.Value><ScaleTransform ScaleX="1.03" ScaleY="1.03"/></Setter.Value></Setter>
                <Setter TargetName="b" Property="RenderTransformOrigin" Value="0.5,0.5"/>
              </Trigger>
              <Trigger Property="IsEnabled" Value="False"><Setter TargetName="b" Property="Opacity" Value="0.55"/></Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
    <Style x:Key="Leve" TargetType="Button">
      <Setter Property="Foreground" Value="#FFF3E9FF"/>
      <Setter Property="FontSize" Value="12.5"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Margin" Value="4,0"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="Button">
            <Border x:Name="b" CornerRadius="13" Padding="13,6" Background="#66120A26" BorderBrush="#55FFFFFF" BorderThickness="1">
              <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#99120A26"/></Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
    <Style x:Key="Modo" TargetType="RadioButton">
      <Setter Property="Foreground" Value="#FFF3E9FF"/>
      <Setter Property="FontSize" Value="12.5"/>
      <Setter Property="FontWeight" Value="SemiBold"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Margin" Value="3,0"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="RadioButton">
            <Border x:Name="b" CornerRadius="13" Padding="12,6" Background="#66120A26" BorderBrush="#55FFFFFF" BorderThickness="1">
              <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#99120A26"/></Trigger>
              <Trigger Property="IsChecked" Value="True">
                <Setter TargetName="b" Property="Background">
                  <Setter.Value>
                    <LinearGradientBrush StartPoint="0,0" EndPoint="1,1">
                      <GradientStop Color="#E6FF3D7F" Offset="0"/>
                      <GradientStop Color="#E6FF8A3D" Offset="1"/>
                    </LinearGradientBrush>
                  </Setter.Value>
                </Setter>
                <Setter TargetName="b" Property="BorderBrush" Value="#FFFFD0E2"/>
              </Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
  </Window.Resources>

  <!-- moldura: brilho por fora + borda em degrade (rosa, roxo, laranja) + filete claro por dentro -->
  <Grid Margin="10">
  <Border CornerRadius="18" Background="#FF140A30" IsHitTestVisible="False">
    <Border.Effect><DropShadowEffect Color="#FFFF3D7F" BlurRadius="22" ShadowDepth="0" Opacity="0.7"/></Border.Effect>
  </Border>
  <Border CornerRadius="18" BorderThickness="2">
    <Border.BorderBrush>
      <LinearGradientBrush StartPoint="0,0" EndPoint="1,1">
        <GradientStop Color="#FFFF3D7F" Offset="0"/>
        <GradientStop Color="#FFB04BFF" Offset="0.5"/>
        <GradientStop Color="#FFFF8A3D" Offset="1"/>
      </LinearGradientBrush>
    </Border.BorderBrush>
    <Border.Background>
      <!-- recorte 16:10 da arte, personagens a direita -->
      <ImageBrush ImageSource="file:///PASTA_DO_LAUNCHER/fundo.jpg" Viewbox="0,0,1440,900" ViewboxUnits="Absolute" Stretch="UniformToFill"/>
    </Border.Background>
    <Grid>
      <!-- escurece a esquerda (titulo) e a parte de baixo (botoes) -->
      <Rectangle IsHitTestVisible="False" RadiusX="16" RadiusY="16">
        <Rectangle.Fill>
          <LinearGradientBrush StartPoint="0,0" EndPoint="1,0">
            <GradientStop Color="#C8140A30" Offset="0"/>
            <GradientStop Color="#70140A30" Offset="0.4"/>
            <GradientStop Color="#00140A30" Offset="0.65"/>
          </LinearGradientBrush>
        </Rectangle.Fill>
      </Rectangle>
      <Rectangle IsHitTestVisible="False" RadiusX="16" RadiusY="16">
        <Rectangle.Fill>
          <LinearGradientBrush StartPoint="0,0" EndPoint="0,1">
            <GradientStop Color="#60100826" Offset="0"/>
            <GradientStop Color="#00100826" Offset="0.14"/>
            <GradientStop Color="#00100826" Offset="0.55"/>
            <GradientStop Color="#E0100826" Offset="1"/>
          </LinearGradientBrush>
        </Rectangle.Fill>
      </Rectangle>

      <!-- barra de cima: arrastar e fechar (Esc tambem fecha) -->
      <Grid VerticalAlignment="Top" Height="40" Background="#01000000" x:Name="Barra">
        <Button x:Name="Fechar" Content="✕" HorizontalAlignment="Right" Width="40" Height="40" Background="Transparent"
                Foreground="#DDFFFFFF" BorderThickness="0" FontSize="15" Cursor="Hand"/>
      </Grid>

      <!-- titulo -->
      <StackPanel Margin="36,46,0,0" HorizontalAlignment="Left" VerticalAlignment="Top">
        <TextBlock Text="GTA 6" FontSize="88" FontWeight="Black" Foreground="White">
          <TextBlock.Effect><DropShadowEffect Color="#FFFF3D7F" BlurRadius="34" ShadowDepth="0" Opacity="0.9"/></TextBlock.Effect>
        </TextBlock>
        <TextBlock FontSize="34" FontWeight="Black" Foreground="#FFFFE3F0" Margin="4,-12,0,0"><Run Text="Build: " FontWeight="SemiBold" Foreground="#FFFFA6C9"/><Run Text="Extremista V1"/>
          <TextBlock.Effect><DropShadowEffect Color="#FFFF3D7F" BlurRadius="22" ShadowDepth="0" Opacity="0.85"/></TextBlock.Effect>
        </TextBlock>
      </StackPanel>

      <!-- baixo: botoes pequenos a esquerda, JOGAR a direita -->
      <Grid VerticalAlignment="Bottom" Margin="32,0,32,26">
        <Grid.ColumnDefinitions>
          <ColumnDefinition Width="*"/>
          <ColumnDefinition Width="250"/>
        </Grid.ColumnDefinitions>
        <StackPanel VerticalAlignment="Bottom" HorizontalAlignment="Left">
          <TextBlock x:Name="Status" Foreground="#FFF3E9FF" FontSize="12.5" Margin="4,0,0,10" TextWrapping="Wrap" MaxWidth="360">
            <TextBlock.Effect><DropShadowEffect Color="Black" BlurRadius="8" ShadowDepth="0" Opacity="0.9"/></TextBlock.Effect>
          </TextBlock>
          <StackPanel Orientation="Horizontal" Margin="-4,0,0,0">
            <Button x:Name="Backup" Style="{StaticResource Leve}" Content="Backup dos saves"/>
            <Button x:Name="PastaSaves" Style="{StaticResource Leve}" Content="Pasta dos saves"/>
            <Button x:Name="PastaLogs" Style="{StaticResource Leve}" Content="Logs"/>
          </StackPanel>
        </StackPanel>
        <StackPanel Grid.Column="1" VerticalAlignment="Bottom">
          <TextBlock Text="COMEÇAR EM" Foreground="#CCFFE3F0" FontSize="11" FontWeight="Bold" HorizontalAlignment="Center" Margin="0,0,0,6"/>
          <StackPanel Orientation="Horizontal" HorizontalAlignment="Center" Margin="0,0,0,12">
            <RadioButton x:Name="ModoInicio" GroupName="Modo" Style="{StaticResource Modo}" Content="Início" IsChecked="True"/>
            <RadioButton x:Name="ModoJason" GroupName="Modo" Style="{StaticResource Modo}" Content="Save Casa Jason"/>
          </StackPanel>
          <Button x:Name="Jogar" Style="{StaticResource Jogar}" Height="66" Content="JOGAR"/>
        </StackPanel>
      </Grid>
      <Border CornerRadius="16" BorderBrush="#30FFFFFF" BorderThickness="1" Margin="3" IsHitTestVisible="False"/>
    </Grid>
  </Border>
  </Grid>
</Window>
'@
# imagens desta pasta; sem fundo.jpg usa um degrade roxo
$xamlTexto = $xamlTexto.Replace('file:///PASTA_DO_LAUNCHER/', ([Uri]"$PSScriptRoot\").AbsoluteUri)
if (-not (Test-Path "$PSScriptRoot\fundo.jpg")) {
  $xamlTexto = $xamlTexto -replace '<ImageBrush [^>]*/>', '<LinearGradientBrush StartPoint="0,0" EndPoint="1,1"><GradientStop Color="#FF2A0F4A" Offset="0"/><GradientStop Color="#FF6A1B6E" Offset="0.6"/><GradientStop Color="#FFB8325E" Offset="1"/></LinearGradientBrush>'
}
if (-not (Test-Path "$PSScriptRoot\icone.ico")) { $xamlTexto = $xamlTexto -replace ' Icon="[^"]*"', '' }
[xml]$xaml = $xamlTexto

$w =[Windows.Markup.XamlReader]::Load((New-Object System.Xml.XmlNodeReader $xaml))
$el = @{}; foreach ($n in 'Fechar','Barra','Backup','PastaSaves','PastaLogs','Jogar','Status','ModoInicio','ModoJason') { $el[$n] = $w.FindName($n) }
$textoModo = @{
  inicio       = 'Início: seus saves (ou um jogo novo). Faz backup sozinho a cada partida.'
  'casa-jason' = 'Casa Jason: começa no capítulo 1, numa pasta de dados separada. Seus saves não são tocados.'
}
$el.ModoInicio.Add_Checked({ $el.Status.Text = $textoModo.inicio })
$el.ModoJason.Add_Checked({ $el.Status.Text = $textoModo.'casa-jason' })

function Save-Backup([string]$tag) {
  if (-not (Test-Path $saves)) { return $null }
  $dst = Join-Path $BackupSaves ("{0}-principal-{1}" -f $tag, (Get-Date -Format 'yyyyMMdd-HHmmss'))
  New-Item -ItemType Directory -Force $BackupSaves | Out-Null
  Copy-Item $saves $dst -Recurse
  # guarda os 15 backups automaticos mais novos
  Get-ChildItem $BackupSaves -Directory -Filter 'auto-*' | Sort LastWriteTime -Descending | Select -Skip 15 | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
  $dst
}

Add-Type -Namespace L -Name U -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);'
$el.Barra.Add_MouseLeftButtonDown({ $w.DragMove() })
$el.Fechar.Add_Click({ $w.Close() })
$w.Add_KeyDown({ if ($_.Key -eq 'Escape') { $w.Close() } })
$el.PastaSaves.Add_Click({ New-Item -ItemType Directory -Force $saves | Out-Null; Start-Process explorer.exe $saves })
$el.PastaLogs.Add_Click({ Start-Process explorer.exe $logs })
$el.Backup.Add_Click({ $d = Save-Backup 'manual'; $el.Status.Text = if ($d) { "Backup feito: $(Split-Path $d -Leaf)" } else { 'Sem saves para copiar.' } })

$el.Jogar.Add_Click({
  if (Get-Process victory, jaxe -ErrorAction SilentlyContinue) { $el.Status.Text = 'O jogo já está aberto (ou um teste está rodando).'; return }
  if (-not $JogoExe -or -not (Test-Path $JogoExe)) {
    $el.Status.Text = 'Escolha o game_scarlett_master.exe do seu dump (só na primeira vez).'
    if (-not (Select-JogoExe) -or -not (Test-Path $JogoExe)) { $el.Status.Text = 'Sem o jogo não dá para abrir. Clique em JOGAR e escolha o game_scarlett_master.exe.'; return }
  }
  $modo = if ($el.ModoJason.IsChecked) { 'casa-jason' } else { 'inicio' }
  $el.Jogar.IsEnabled = $false; $el.Jogar.Content = 'ABRINDO...'; $el.ModoInicio.IsEnabled = $false; $el.ModoJason.IsEnabled = $false
  $null = Save-Backup 'auto'
  Start-Process powershell.exe -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$jogar`" -Save $modo" -WorkingDirectory $raiz -WindowStyle Hidden
  $el.Status.Text = if ($modo -eq 'casa-jason') { 'Abrindo na casa do Jason...' } else { 'Backup dos saves feito. Preparando o jogo...' }
  $script:espera = 0
  $t = New-Object Windows.Threading.DispatcherTimer; $t.Interval = [TimeSpan]::FromSeconds(2)
  $t.Add_Tick({
    $script:espera += 2
    $g = Get-Process victory -ErrorAction SilentlyContinue | ? { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -notmatch 'Preparing|\.exe$' } | Select -First 1
    if ($g) { $this.Stop(); [void][L.U]::SetForegroundWindow($g.MainWindowHandle); $w.Close() }
    elseif ($script:espera -ge 300) { $this.Stop(); $el.Jogar.IsEnabled = $true; $el.Jogar.Content = 'JOGAR'; $el.ModoInicio.IsEnabled = $true; $el.ModoJason.IsEnabled = $true; $el.Status.Text = 'O jogo não abriu em 5 min. Veja os logs.' }
  })
  $t.Start()
})

$el.Status.Text = $textoModo.inicio

if ($Foto) {
  $w.WindowStartupLocation = 'Manual'; $w.Left = -5000; $w.ShowActivated = $false; $w.Show()
  $w.Dispatcher.Invoke([Action]{}, [Windows.Threading.DispatcherPriority]::ApplicationIdle)
  $rtb = New-Object Windows.Media.Imaging.RenderTargetBitmap 740, 470, 96, 96, ([Windows.Media.PixelFormats]::Pbgra32)
  $rtb.Render($w.Content)
  $enc = New-Object Windows.Media.Imaging.PngBitmapEncoder; $enc.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($rtb))
  $fs = [IO.File]::Create($Foto); $enc.Save($fs); $fs.Close(); $w.Close(); return
}
[void]$w.ShowDialog()
