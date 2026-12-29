# Abre el launcher en Windows, comprueba que la ventana se dibuja, responde y se recupera al minimizarla, y mide su memoria.
param([string]$Exe, [string]$Salida = ".", [int]$MaximoMB = 40)
$ErrorActionPreference = "Stop"
# El motivo de un fallo queda a la vista en la página de la compilación.
trap { Write-Host "::error title=Ventana::$_"; exit 1 }
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @"
using System; using System.Runtime.InteropServices;
public struct Caja { public int X0, Y0, X1, Y1; }
public static class V {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out Caja r);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref System.Drawing.Point p);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr tras, int x, int y, int w, int a, uint f);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
}
"@ -ReferencedAssemblies System.Drawing, System.Drawing.Primitives
[void][V]::SetProcessDPIAware()

function Medir($nombre) {
  $p.Refresh()
  $privada = [math]::Round((Get-Counter "\Process($($p.ProcessName)*)\Working Set - Private").CounterSamples[0].CookedValue / 1MB, 1)
  Write-Host "::notice title=Memoria::${nombre}: $privada MB (Administrador de tareas), $([math]::Round($p.WorkingSet64 / 1MB, 1)) MB contando lo compartido"
  if ($privada -gt $MaximoMB) { throw "$nombre gasta $privada MB; el máximo es $MaximoMB MB" }
}
function Capturar($nombre) {
  $r = New-Object Caja; [void][V]::GetClientRect($h, [ref]$r)
  $o = New-Object System.Drawing.Point 0, 0; [void][V]::ClientToScreen($h, [ref]$o)
  $b = New-Object System.Drawing.Bitmap $r.X1, $r.Y1
  [System.Drawing.Graphics]::FromImage($b).CopyFromScreen($o, [System.Drawing.Point]::Empty, $b.Size)
  $b.Save("$Salida/$nombre.png")
  $script:origen = $o; $script:escala = $r.X1 / 1040
  # Un punto del corte rojo y otro del margen del papel, donde nunca hay texto: si no están, no se ha dibujado.
  foreach ($c in @(@(0.355, 0.97, 195, 18, 47), @(0.985, 0.5, 242, 239, 230))) {
    $q = $b.GetPixel([int]($r.X1 * $c[0]), [int]($r.Y1 * $c[1]))
    if ([math]::Abs($q.R - $c[2]) + [math]::Abs($q.G - $c[3]) + [math]::Abs($q.B - $c[4]) -gt 12) { throw "${nombre}: la ventana no se ve bien en $($c[0]), $($c[1]): $q" }
  }
  Write-Host "::notice title=Ventana::${nombre}: $($r.X1)x$($r.Y1), dibujada"
}

$p = Start-Process $Exe -PassThru
Start-Sleep 10
if ($p.HasExited) { throw "El launcher se cerró solo con el código $($p.ExitCode)" }
$p.Refresh(); $h = $p.MainWindowHandle
# Siempre encima, para que la consola de la compilación no la tape en las capturas.
[void][V]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 3); Start-Sleep 1
Capturar "1-inicio"; Medir "Abierto"
[void][V]::ShowWindow($h, 6); Start-Sleep 3
if (-not [V]::IsIconic($h)) { throw "La ventana no se minimizó" }
Medir "Minimizado (así queda mientras juegas)"
[void][V]::ShowWindow($h, 9); Start-Sleep 2
Capturar "2-restaurado"
# Pulsa la pestaña Ajustes: el botón grande pediría un inicio de sesión de verdad.
[void][V]::SetCursorPos($origen.X + [int](710 * $escala), $origen.Y + [int](32 * $escala)); Start-Sleep -Milliseconds 300
[V]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 100; [V]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep 1
Capturar "3-ajustes"
if ((Get-FileHash "$Salida/2-restaurado.png").Hash -eq (Get-FileHash "$Salida/3-ajustes.png").Hash) { throw "La ventana no responde al ratón" }
[void]$p.CloseMainWindow()
if (-not $p.WaitForExit(5000)) { throw "El launcher no se cerró" }
