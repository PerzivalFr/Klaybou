using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using Tmds.DBus.Protocol;

namespace Klaybou;

// Une fenêtre X11 n'entend pas le clavier d'un jeu Wayland : c'est KDE qui guette les touches et nous prévient.
public static class Shortcuts
{
    const string Service = "org.kde.kglobalaccel", Global = "org.kde.KGlobalAccel", Component = "klaybou";
    const uint PresentNotSaved = 2 | 4;
    const int Keypad = 0x20000000;

    static readonly Dictionary<Key, int> Special = new()
    {
        { Key.Insert, 0x01000006 }, { Key.Delete, 0x01000007 }, { Key.Pause, 0x01000008 }, { Key.Home, 0x01000010 }, { Key.End, 0x01000011 },
        { Key.Left, 0x01000012 }, { Key.Up, 0x01000013 }, { Key.Right, 0x01000014 }, { Key.Down, 0x01000015 }, { Key.PageUp, 0x01000016 }, { Key.PageDown, 0x01000017 },
        { Key.Scroll, 0x01000026 }, { Key.Space, 0x20 }, { Key.Add, Keypad | '+' }, { Key.Subtract, Keypad | '-' }, { Key.Multiply, Keypad | '*' }, { Key.Divide, Keypad | '/' }
    };
    static readonly (KeyModifiers Held, string Name, string Label, int Code)[] Held =
    {
        (KeyModifiers.Control, "Control", "Ctrl", 0x04000000), (KeyModifiers.Alt, "Alt", "Alt", 0x08000000), (KeyModifiers.Shift, "Shift", "Maj", 0x02000000), (KeyModifiers.Meta, "Windows", "Meta", 0x10000000)
    };

    static readonly TimeSpan Limit = TimeSpan.FromSeconds(3);
    static readonly SemaphoreSlim turn = new(1);
    static readonly HashSet<string> taken = new();
    static DBusConnection bus;
    static string known = "";
    static bool paused;
    static PosixSignalRegistration stopped;

    public static readonly bool Works = OperatingSystem.IsLinux() && (Environment.GetEnvironmentVariable("XDG_CURRENT_DESKTOP") ?? "").Contains("KDE");

    public static event Action<string> Pressed = delegate { };

    public static void Listen()
    {
        if (!Works) return;
        Settings.Changed += Renew;
        AppDomain.CurrentDomain.ProcessExit += (_, _) => Free();
        // Depuis .NET 10, ProcessExit n'arrive plus quand un signal arrête l'application, comme le fait install.sh.
        stopped = PosixSignalRegistration.Create(PosixSignal.SIGTERM, _ => Free());
        Renew();
    }

    // Sans cette pause, la touche qu'on veut réattribuer déclencherait son ancienne action.
    public static void Pause(bool on)
    {
        paused = on;
        Renew();
    }

    public static bool IsTaken(string name) { lock (taken) return taken.Contains(name); }

    static void Renew()
    {
        if (!Works) return;
        var wanted = Ui.Shortcuts.ToDictionary(s => s.Key, s => paused ? "" : Settings.Keys[s.Key]);
        var key = string.Join("|", wanted.Values);
        if (key == known || known == "" && wanted.Values.All(v => v == "")) return;
        known = key;
        Task.Run(() => Apply(wanted));
    }

    static async Task Apply(Dictionary<string, string> wanted)
    {
        await turn.WaitAsync();
        try
        {
            if (bus == null) await Connect();
            // Tout libérer d'abord, sinon deux touches échangées se gêneraient.
            foreach (var name in wanted.Keys) await Bind(name, 0);
            foreach (var (name, text) in wanted)
            {
                var code = Read(text, out var held, out var key) ? Code(held, key) : 0;
                // KDE donnerait la même touche à deux applications sans rien dire.
                var refused = code != 0 && (!await IsFree(code) || await Bind(name, code) != code);
                lock (taken) if (refused) taken.Add(name); else taken.Remove(name);
            }
        }
        catch (Exception e) when (e is DBusExceptionBase or TimeoutException or IOException or SocketException or InvalidOperationException)
        {
            bus?.Dispose();
            bus = null;
            known = "";
        }
        finally { turn.Release(); }
    }

    // Sinon KDE garderait les touches pour un Klaybou fermé.
    static void Free()
    {
        if (bus == null) return;
        try { Task.WhenAll(Ui.Shortcuts.Select(s => bus.CallMethodAsync(Message("unRegister", "as", (ref MessageWriter w) => w.WriteArray(Action(s.Key)))))).Wait(TimeSpan.FromSeconds(1)); }
        catch (Exception e) when (e is AggregateException or DBusExceptionBase or InvalidOperationException) { }
    }

    static async Task Connect()
    {
        var fresh = new DBusConnection(DBusAddress.Session);
        await fresh.ConnectAsync();
        bus = fresh;
        foreach (var shortcut in Ui.Shortcuts) await fresh.CallMethodAsync(Message("doRegister", "as", (ref MessageWriter w) => w.WriteArray(Action(shortcut.Key))));
        var path = await fresh.CallMethodAsync(Message("getComponent", "s", (ref MessageWriter w) => w.WriteString(Component)), (Message m, object _) => m.GetBodyReader().ReadObjectPathAsString(), null);
        await fresh.WatchSignalAsync(Service, path, "org.kde.kglobalaccel.Component", "globalShortcutPressed", (Message m, object _) =>
        {
            var reader = m.GetBodyReader();
            reader.ReadString();
            return reader.ReadString();
        }, (Exception e, string name) => { if (e == null) Dispatcher.UIThread.Post(() => Pressed(name)); }, null, false, ObserverFlags.None);
    }

    static string[] Action(string name) => new[] { Component, name, "Klaybou", Say.It(Ui.Shortcuts.First(s => s.Key == name).Value) };

    static Task<bool> IsFree(int code) => bus.CallMethodAsync(Message("isGlobalShortcutAvailable", "is", (ref MessageWriter w) =>
    {
        w.WriteInt32(code);
        w.WriteString(Component);
    }), (Message m, object _) => m.GetBodyReader().ReadBool(), null).WaitAsync(Limit);

    // Rend la touche vraiment obtenue.
    static Task<int> Bind(string name, int code) => bus.CallMethodAsync(Message("setShortcut", "asaiu", (ref MessageWriter w) =>
    {
        w.WriteArray(Action(name));
        w.WriteArray(code == 0 ? Array.Empty<int>() : new[] { code });
        w.WriteUInt32(PresentNotSaved);
    }), (Message m, object _) => m.GetBodyReader().ReadArrayOfInt32().FirstOrDefault(), null).WaitAsync(Limit);

    delegate void Fill(ref MessageWriter writer);

    static MessageBuffer Message(string method, string signature, Fill fill)
    {
        var writer = bus.GetMessageWriter();
        try
        {
            writer.WriteMethodCallHeader(Service, "/kglobalaccel", Global, method, signature);
            fill(ref writer);
            return writer.CreateMessage();
        }
        finally { writer.Dispose(); }
    }

    static int Code(KeyModifiers held, Key key)
    {
        var code = key is >= Key.A and <= Key.Z ? 'A' + (key - Key.A) : key is >= Key.F1 and <= Key.F24 ? 0x01000030 + (key - Key.F1) : key is >= Key.NumPad0 and <= Key.NumPad9 ? Keypad | '0' + (key - Key.NumPad0) : Special.GetValueOrDefault(key);
        return code == 0 ? 0 : Held.Where(h => held.HasFlag(h.Held)).Aggregate(code, (all, h) => all | h.Code);
    }

    static bool Read(string text, out KeyModifiers held, out Key key)
    {
        held = KeyModifiers.None;
        key = Key.None;
        var parts = text.Split('+');
        foreach (var part in parts[..^1])
        {
            var one = Held.FirstOrDefault(h => h.Name == part);
            if (one.Name == null) return false;
            held |= one.Held;
        }
        return Enum.TryParse(parts[^1], out key) && Fits(held, key);
    }

    static bool IsModifier(Key key) => key is Key.None or Key.LeftCtrl or Key.RightCtrl or Key.LeftAlt or Key.RightAlt or Key.LeftShift or Key.RightShift or Key.LWin or Key.RWin or Key.DeadCharProcessed or Key.ImeProcessed;

    // Une lettre seule ne pourrait plus s'écrire nulle part.
    static bool Fits(KeyModifiers held, Key key) => Code(held, key) != 0 && ((held & ~KeyModifiers.Shift) != 0 || key is >= Key.F1 and <= Key.F24 or >= Key.NumPad0 and <= Key.NumPad9 or Key.Add or Key.Subtract or Key.Multiply or Key.Divide or Key.Pause or Key.Scroll or Key.Insert);

    // Vide si cette touche ne convient pas.
    static string Write(KeyModifiers held, Key key) => Fits(held, key) ? string.Join("+", Held.Where(h => held.HasFlag(h.Held)).Select(h => h.Name).Append(key.ToString())) : "";

    public static string Label(string text)
    {
        if (!Read(text, out var held, out var key)) return "";
        var sign = key switch { Key.Add => "+", Key.Subtract => "-", Key.Multiply => "*", Key.Divide => "/", >= Key.NumPad0 and <= Key.NumPad9 => (key - Key.NumPad0).ToString(), _ => null };
        return string.Join(" + ", Held.Where(h => held.HasFlag(h.Held)).Select(h => Say.It(h.Label)).Append(sign == null ? key.ToString() : "Num " + sign));
    }

    // Donne la combinaison pressée, « Escape », ou rien si elle ne convient pas. La réponse dit si elle a servi.
    public static void Catch(Window window, Func<string, bool> use) => window.AddHandler(InputElement.KeyDownEvent, (_, e) =>
    {
        if (!IsModifier(e.Key)) e.Handled = use(e.Key == Key.Escape ? "Escape" : Write(e.KeyModifiers, e.Key));
    }, Avalonia.Interactivity.RoutingStrategies.Tunnel);
}
