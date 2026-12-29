param([Parameter(Mandatory=$true)][string]$Exe, [Parameter(Mandatory=$true)][string]$Ico)
# Ajoute l'icone sakura.ico (RT_ICON + RT_GROUP_ICON) dans un exe deja compile.
$code = @"
using System;
using System.Runtime.InteropServices;
public static class IconEmbed {
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    static extern IntPtr BeginUpdateResource(string fileName, bool deleteExisting);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool UpdateResource(IntPtr h, IntPtr type, IntPtr name, ushort lang, byte[] data, uint size);
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool EndUpdateResource(IntPtr h, bool discard);

    public static string Run(string exe, byte[] ico) {
        int n = BitConverter.ToUInt16(ico, 4);
        IntPtr h = BeginUpdateResource(exe, false);
        if (h == IntPtr.Zero) return "BeginUpdateResource: " + Marshal.GetLastWin32Error();
        byte[] grp = new byte[6 + 14 * n];
        grp[0] = 0; grp[1] = 0; grp[2] = 1; grp[3] = 0;
        grp[4] = (byte)(n & 255); grp[5] = (byte)(n >> 8);
        for (int i = 0; i < n; i++) {
            int o = 6 + 16 * i;
            byte w = ico[o], hh = ico[o + 1], cc = ico[o + 2];
            ushort planes = BitConverter.ToUInt16(ico, o + 4);
            ushort bpp = BitConverter.ToUInt16(ico, o + 6);
            uint size = BitConverter.ToUInt32(ico, o + 8);
            uint off = BitConverter.ToUInt32(ico, o + 12);
            byte[] data = new byte[size];
            Array.Copy(ico, off, data, 0, size);
            ushort id = (ushort)(i + 1);
            bool ok = UpdateResource(h, (IntPtr)3, (IntPtr)id, 0, data, size);
            if (!ok) { EndUpdateResource(h, true); return "UpdateResource RT_ICON " + id + ": " + Marshal.GetLastWin32Error(); }
            int g = 6 + 14 * i;
            grp[g] = w; grp[g + 1] = hh; grp[g + 2] = cc; grp[g + 3] = 0;
            grp[g + 4] = (byte)(planes & 255); grp[g + 5] = (byte)(planes >> 8);
            grp[g + 6] = (byte)(bpp & 255); grp[g + 7] = (byte)(bpp >> 8);
            grp[g + 8] = (byte)(size & 255); grp[g + 9] = (byte)((size >> 8) & 255);
            grp[g + 10] = (byte)((size >> 16) & 255); grp[g + 11] = (byte)((size >> 24) & 255);
            grp[g + 12] = (byte)(id & 255); grp[g + 13] = (byte)(id >> 8);
        }
        bool gok = UpdateResource(h, (IntPtr)14, (IntPtr)1, 0, grp, (uint)grp.Length);
        if (!gok) { EndUpdateResource(h, true); return "UpdateResource RT_GROUP_ICON: " + Marshal.GetLastWin32Error(); }
        bool done = EndUpdateResource(h, false);
        if (!done) return "EndUpdateResource: " + Marshal.GetLastWin32Error();
        return "ok";
    }
}
"@
Add-Type -TypeDefinition $code
$icoBytes = [System.IO.File]::ReadAllBytes($Ico)
$res = [IconEmbed]::Run($Exe, $icoBytes)
Write-Output ("icon: " + $res)
if ($res -ne "ok") { exit 1 }
