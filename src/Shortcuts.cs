using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows.Input;
using System.Windows.Interop;

namespace Klaybou
{
    public static class Shortcuts
    {
        const int Hotkey = 0x0312;
        const uint NoRepeat = 0x4000;
        static readonly IntPtr MessageOnly = new IntPtr(-3);

        [DllImport("user32.dll")] static extern bool RegisterHotKey(IntPtr h, int id, uint modifiers, uint key);
        [DllImport("user32.dll")] static extern bool UnregisterHotKey(IntPtr h, int id);
        [DllImport("user32.dll")] static extern uint MapVirtualKey(uint code, uint kind);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetKeyNameText(int place, StringBuilder name, int size);

        static readonly Dictionary<Key, string> Pad = new Dictionary<Key, string> { { Key.Add, "+" }, { Key.Subtract, "-" }, { Key.Multiply, "*" }, { Key.Divide, "/" }, { Key.Decimal, "." } };
        static readonly HashSet<string> taken = new HashSet<string>();
        static HwndSource inbox;
        static bool paused;

        public static event Action<string> Pressed = delegate { };

        public static void Listen()
        {
            if (inbox != null) return;
            inbox = new HwndSource(new HwndSourceParameters("Klaybou keys") { ParentWindow = MessageOnly, WindowStyle = 0 });
            inbox.AddHook((IntPtr h, int message, IntPtr id, IntPtr data, ref bool handled) =>
            {
                if (message != Hotkey) return IntPtr.Zero;
                handled = true;
                var name = Settings.Keys.Keys.ElementAtOrDefault(id.ToInt32() - 1);
                if (name != null) Pressed(name);
                return IntPtr.Zero;
            });
            Settings.Changed += Renew;
            Renew();
        }

        // Sans cette pause, la touche qu'on veut réattribuer déclencherait son ancienne action.
        public static void Pause(bool on)
        {
            paused = on;
            Renew();
        }

        public static bool IsTaken(string name) { return taken.Contains(name); }

        static void Renew()
        {
            if (inbox == null) return;
            taken.Clear();
            // Tout libérer d'abord, sinon deux touches échangées se gêneraient.
            for (var old = 1; old <= Settings.Keys.Count; old++) UnregisterHotKey(inbox.Handle, old);
            var id = 0;
            foreach (var key in Settings.Keys)
            {
                id++;
                ModifierKeys modifiers;
                Key pressed;
                if (paused || !Read(key.Value, out modifiers, out pressed)) continue;
                if (!RegisterHotKey(inbox.Handle, id, (uint)modifiers | NoRepeat, (uint)KeyInterop.VirtualKeyFromKey(pressed))) taken.Add(key.Key);
            }
        }

        static bool Read(string text, out ModifierKeys modifiers, out Key key)
        {
            modifiers = ModifierKeys.None;
            key = Key.None;
            var parts = text.Split('+');
            foreach (var part in parts.Take(parts.Length - 1))
            {
                ModifierKeys one;
                if (!Enum.TryParse(part, out one)) return false;
                modifiers |= one;
            }
            return Enum.TryParse(parts.Last(), out key) && Enum.IsDefined(typeof(Key), key) && Fits(modifiers, key);
        }

        public static bool IsModifier(Key key)
        {
            return new[] { Key.LeftCtrl, Key.RightCtrl, Key.LeftAlt, Key.RightAlt, Key.LeftShift, Key.RightShift, Key.LWin, Key.RWin, Key.None, Key.DeadCharProcessed, Key.ImeProcessed }.Contains(key);
        }

        // Une lettre seule ne pourrait plus s'écrire nulle part.
        static bool Fits(ModifierKeys modifiers, Key key)
        {
            if (IsModifier(key) || key == Key.Escape) return false;
            return (modifiers & ~ModifierKeys.Shift) != 0 || key >= Key.F1 && key <= Key.F24 || key >= Key.NumPad0 && key <= Key.Divide || key == Key.Pause || key == Key.Scroll || key == Key.Insert;
        }

        // Vide si cette touche ne convient pas.
        public static string Write(ModifierKeys modifiers, Key key)
        {
            if (!Fits(modifiers, key)) return "";
            var held = new[] { ModifierKeys.Control, ModifierKeys.Alt, ModifierKeys.Shift, ModifierKeys.Windows }.Where(m => (modifiers & m) != 0).Select(m => m.ToString());
            return string.Join("+", held.Concat(new[] { key.ToString() }));
        }

        public static string Label(string text)
        {
            ModifierKeys modifiers;
            Key key;
            if (!Read(text, out modifiers, out key)) return "";
            var words = new List<string>();
            if ((modifiers & ModifierKeys.Control) != 0) words.Add("Ctrl");
            if ((modifiers & ModifierKeys.Alt) != 0) words.Add("Alt");
            if ((modifiers & ModifierKeys.Shift) != 0) words.Add(Say.It("Maj"));
            if ((modifiers & ModifierKeys.Windows) != 0) words.Add("Win");
            words.Add(NameOf(key));
            return string.Join(" + ", words);
        }

        static string NameOf(Key key)
        {
            if (key >= Key.F1 && key <= Key.F24 || key == Key.Pause) return key.ToString();
            if (key >= Key.NumPad0 && key <= Key.NumPad9) return "Num " + (key - Key.NumPad0);
            string sign;
            if (Pad.TryGetValue(key, out sign)) return "Num " + sign;
            var place = MapVirtualKey((uint)KeyInterop.VirtualKeyFromKey(key), 0);
            var extended = new[] { Key.Insert, Key.Delete, Key.Home, Key.End, Key.PageUp, Key.PageDown, Key.Left, Key.Right, Key.Up, Key.Down }.Contains(key);
            var name = new StringBuilder(64);
            return place != 0 && GetKeyNameText((int)(place << 16) | (extended ? 1 << 24 : 0), name, name.Capacity) > 0 ? name.ToString() : key.ToString();
        }
    }
}
