// Build: extreme - os dois .exe da raiz do pacote pronto (fonte deles, GPL-3.0).
//   Jogar extreme.exe           abre o launcher (extremista\launcher\launcher.ps1) sem janela do PowerShell
//   Preparar shaders (1a vez).exe  roda extremista\jogar-extremista.ps1 -Preparar numa janela (mostra o progresso)
// Quem compila os dois e monta o zip e o extremista\pacote\montar-pacote.ps1 (csc do .NET Framework 4, que ja vem no Windows):
//   csc /target:winexe /win32icon:icone.ico /r:System.Windows.Forms.dll /out:"Jogar extreme.exe" abrir.cs
//   csc /target:winexe /win32icon:icone.ico /r:System.Windows.Forms.dll /define:PREPARAR /out:"Preparar shaders (1a vez).exe" abrir.cs
using System;
using System.Diagnostics;
using System.IO;
using System.Windows.Forms;

static class Abrir
{
    [STAThread]
    static void Main()
    {
        string raiz = AppDomain.CurrentDomain.BaseDirectory;
#if PREPARAR
        string ps1 = Path.Combine(raiz, @"extremista\jogar-extremista.ps1");
        string args = "-NoProfile -ExecutionPolicy Bypass -NoExit -File \"" + ps1 + "\" -Preparar";
        bool janela = true;
#else
        string ps1 = Path.Combine(raiz, @"extremista\launcher\launcher.ps1");
        string args = "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"" + ps1 + "\"";
        bool janela = false;
#endif
        if (!File.Exists(ps1))
        {
            MessageBox.Show("Nao achei:\n" + ps1 + "\n\nDeixe este .exe na pasta do extreme, junto das outras pastas.",
                "Build: extreme", MessageBoxButtons.OK, MessageBoxIcon.Error);
            return;
        }
        var si = new ProcessStartInfo("powershell.exe", args);
        si.WorkingDirectory = raiz;
        si.UseShellExecute = janela;
        si.CreateNoWindow = !janela;
        try { Process.Start(si); }
        catch (Exception e)
        {
            MessageBox.Show("Nao consegui abrir o PowerShell do Windows:\n" + e.Message,
                "Build: extreme", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
    }
}
