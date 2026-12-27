using System;
using System.Diagnostics;

namespace Klaybou;

public static class Music
{
    static bool missing;

    public static bool IsPlaying()
    {
        if (missing || !Settings.Dances) return false;
        try
        {
            if (OperatingSystem.IsLinux()) return Ask("playerctl", "-a", "status").Contains("Playing");
            if (OperatingSystem.IsMacOS()) return Ask("osascript", "-e", "if application \"Spotify\" is running then tell application \"Spotify\" to if player state is playing then return \"Playing\"", "-e", "if application \"Music\" is running then tell application \"Music\" to if player state is playing then return \"Playing\"").Contains("Playing");
        }
        catch (Exception e) when (e is System.ComponentModel.Win32Exception or InvalidOperationException) { missing = true; }
        return false;
    }

    static string Ask(string program, params string[] arguments)
    {
        var info = new ProcessStartInfo(program) { RedirectStandardOutput = true, RedirectStandardError = true, UseShellExecute = false };
        foreach (var argument in arguments) info.ArgumentList.Add(argument);
        using var process = Process.Start(info);
        if (!process.WaitForExit(3000)) { process.Kill(); return ""; }
        return process.StandardOutput.ReadToEnd();
    }
}
