' Abre o launcher do ExtremistaV1 sem janela de console. Crie um atalho para este arquivo na area de trabalho.
d = CreateObject("Scripting.FileSystemObject").GetParentFolderName(WScript.ScriptFullName)
CreateObject("WScript.Shell").Run "powershell.exe -NoProfile -STA -ExecutionPolicy Bypass -WindowStyle Hidden -File """ & d & "\launcher.ps1""", 0, False
