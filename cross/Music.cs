using System;
using System.Diagnostics;
using System.Linq;
using System.Threading.Tasks;
using Tmds.DBus.Protocol;

namespace Klaybou;

public static class Music
{
    const string Player = "org.mpris.MediaPlayer2.";
    static readonly TimeSpan Patience = TimeSpan.FromSeconds(2);
    static bool missing;
    static DBusConnection bus;

    public static bool IsPlaying()
    {
        if (missing || !Settings.Dances) return false;
        try
        {
            if (OperatingSystem.IsLinux()) return Task.Run(PlayersAreOn).WaitAsync(Patience).GetAwaiter().GetResult();
            if (OperatingSystem.IsMacOS()) return Ask("osascript", "-e", "if application \"Spotify\" is running then tell application \"Spotify\" to if player state is playing then return \"Playing\"", "-e", "if application \"Music\" is running then tell application \"Music\" to if player state is playing then return \"Playing\"").Contains("Playing");
        }
        catch (Exception e) when (e is System.ComponentModel.Win32Exception or InvalidOperationException) { missing = true; }
        catch (Exception e) when (e is DBusExceptionBase or TimeoutException or System.IO.IOException or System.Net.Sockets.SocketException)
        {
            bus?.Dispose();
            bus = null;
        }
        return false;
    }

    // Les lecteurs et les navigateurs annoncent leur lecture sur le bus de la session.
    static async Task<bool> PlayersAreOn()
    {
        if (bus == null)
        {
            if (string.IsNullOrEmpty(DBusAddress.Session)) return false;
            var fresh = new DBusConnection(DBusAddress.Session);
            await fresh.ConnectAsync();
            bus = fresh;
        }
        foreach (var service in (await bus.ListServicesAsync()).Where(s => s.StartsWith(Player, StringComparison.Ordinal)))
        {
            try { if (await bus.CallMethodAsync(StatusOf(service), (Message m, object _) => m.GetBodyReader().ReadVariantValue().GetString(), null) == "Playing") return true; }
            catch (DBusErrorReplyException) { }
        }
        return false;
    }

    static MessageBuffer StatusOf(string service)
    {
        using var writer = bus.GetMessageWriter();
        writer.WriteMethodCallHeader(service, "/org/mpris/MediaPlayer2", "org.freedesktop.DBus.Properties", "Get", "ss");
        writer.WriteString("org.mpris.MediaPlayer2.Player");
        writer.WriteString("PlaybackStatus");
        return writer.CreateMessage();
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
