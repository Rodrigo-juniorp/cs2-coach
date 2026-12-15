# Gera o icon.ico do CS2 Coach a partir do mesmo desenho que o app pinta em
# `src/icon.rs` (mira dourada sobre disco escuro).
#
# Os frames sao gravados como DIB 32bpp + mascara AND, o formato ICO classico
# que qualquer versao do Windows le (PNG dentro de .ico so e entendido pelo
# Explorer, nao pelo System.Drawing nem por ferramentas antigas).
#
# Uso:
#   powershell -ExecutionPolicy Bypass -File tools/make-icon.ps1
#   powershell -ExecutionPolicy Bypass -File tools/make-icon.ps1 -OutFile C:\caminho\icon.ico
#   powershell -ExecutionPolicy Bypass -File tools/make-icon.ps1 -Preview preview.png

param(
    [string]$OutFile = (Join-Path (Split-Path -Parent $PSScriptRoot) "assets\icon.ico"),
    [string]$Preview,
    [int[]]$Sizes = @(16, 24, 32, 48, 64, 128)
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

if (-not ("Cs2Icon" -as [type])) {
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;

public static class Cs2Icon
{
    static readonly Color Fundo  = Color.FromArgb(255, 18, 22, 28);
    static readonly Color Anel   = Color.FromArgb(255, 52, 62, 76);
    static readonly Color Accent = Color.FromArgb(255, 245, 166, 35);

    // Espaco normalizado de 256x256 — identico a src/icon.rs.
    static Color CorEm(double x, double y)
    {
        double dx = x - 128.0, dy = y - 128.0;
        double dist = Math.Sqrt(dx * dx + dy * dy);
        bool barraH = Math.Abs(dy) <= 7 && ((x >= 24 && x <= 102) || (x >= 154 && x <= 232));
        bool barraV = Math.Abs(dx) <= 7 && ((y >= 24 && y <= 102) || (y >= 154 && y <= 232));
        if (barraH || barraV) return Accent;
        if (dist <= 6) return Accent;
        if (dist <= 122) return dist >= 119 ? Anel : Fundo;
        return Color.Transparent;
    }

    public static Bitmap Render(int size)
    {
        var bmp = new Bitmap(size, size, PixelFormat.Format32bppArgb);
        const int amostras = 4;
        double passo = 1.0 / amostras;
        double escala = 256.0 / size;

        for (int py = 0; py < size; py++)
        for (int px = 0; px < size; px++)
        {
            double r = 0, g = 0, b = 0, a = 0;
            for (int sy = 0; sy < amostras; sy++)
            for (int sx = 0; sx < amostras; sx++)
            {
                double x = (px + (sx + 0.5) * passo) * escala;
                double y = (py + (sy + 0.5) * passo) * escala;
                Color c = CorEm(x, y);
                if (c.A == 0) continue;
                double al = c.A / 255.0;
                r += c.R * al; g += c.G * al; b += c.B * al; a += al;
            }
            int n = amostras * amostras;
            if (a <= 0) continue;
            bmp.SetPixel(px, py, Color.FromArgb(
                (int)Math.Round(a / n * 255.0),
                (int)Math.Round(r / a),
                (int)Math.Round(g / a),
                (int)Math.Round(b / a)));
        }
        return bmp;
    }

    static byte[] Frame(Bitmap bmp)
    {
        int w = bmp.Width, h = bmp.Height;
        var data = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
        byte[] pixels = new byte[data.Stride * h];
        Marshal.Copy(data.Scan0, pixels, 0, pixels.Length);
        bmp.UnlockBits(data);

        int maskStride = ((w + 31) / 32) * 4;
        using (var ms = new MemoryStream())
        using (var bw = new BinaryWriter(ms))
        {
            bw.Write(40);                          // BITMAPINFOHEADER
            bw.Write(w);
            bw.Write(h * 2);                       // altura dobrada: XOR + AND
            bw.Write((short)1);
            bw.Write((short)32);
            bw.Write(0);                           // BI_RGB
            bw.Write(w * h * 4 + maskStride * h);
            bw.Write(0); bw.Write(0); bw.Write(0); bw.Write(0);

            for (int y = h - 1; y >= 0; y--)       // BMP e bottom-up
                bw.Write(pixels, y * data.Stride, w * 4);

            byte[] row = new byte[maskStride];
            for (int y = h - 1; y >= 0; y--)
            {
                Array.Clear(row, 0, maskStride);
                for (int x = 0; x < w; x++)
                    if (pixels[y * data.Stride + x * 4 + 3] == 0)
                        row[x / 8] |= (byte)(0x80 >> (x % 8));
                bw.Write(row);
            }
            bw.Flush();
            return ms.ToArray();
        }
    }

    public static void Build(string path, int[] sizes)
    {
        var frames = new List<byte[]>();
        foreach (int s in sizes)
            using (var bmp = Render(s))
                frames.Add(Frame(bmp));

        using (var fs = File.Create(path))
        using (var bw = new BinaryWriter(fs))
        {
            bw.Write((ushort)0);                   // reservado
            bw.Write((ushort)1);                   // tipo: icone
            bw.Write((ushort)sizes.Length);
            int offset = 6 + 16 * sizes.Length;
            for (int i = 0; i < sizes.Length; i++)
            {
                int s = sizes[i];
                bw.Write((byte)(s >= 256 ? 0 : s));
                bw.Write((byte)(s >= 256 ? 0 : s));
                bw.Write((byte)0);
                bw.Write((byte)0);
                bw.Write((ushort)1);
                bw.Write((ushort)32);
                bw.Write((uint)frames[i].Length);
                bw.Write((uint)offset);
                offset += frames[i].Length;
            }
            foreach (var f in frames) bw.Write(f);
        }
    }
}
"@
}

$dir = Split-Path -Parent $OutFile
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }

[Cs2Icon]::Build($OutFile, $Sizes)
Write-Host "icon.ico: $OutFile ($([math]::Round((Get-Item $OutFile).Length / 1KB, 1)) KB)" -ForegroundColor Green

# Confere que o Windows consegue abrir cada frame.
foreach ($s in $Sizes) {
    $icone = New-Object System.Drawing.Icon($OutFile, $s, $s)
    if ($icone.Width -le 0) { throw "frame $s invalido" }
    $icone.Dispose()
}

if ($Preview) {
    $png = [Cs2Icon]::Render(128)
    $png.Save($Preview, [System.Drawing.Imaging.ImageFormat]::Png)
    $png.Dispose()
    Write-Host "preview: $Preview"
}
