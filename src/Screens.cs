using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;

namespace Klaybou
{
    public static class Screens
    {
        const int Peek = 2, Grip = 60;

        delegate bool Visit(IntPtr monitor, IntPtr dc, ref Win.Rect bounds, IntPtr data);

        [DllImport("user32.dll")] static extern bool EnumDisplayMonitors(IntPtr dc, IntPtr clip, Visit visit, IntPtr data);

        public static List<Win.Rect> All()
        {
            var found = new List<Win.Rect>();
            EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, (IntPtr m, IntPtr dc, ref Win.Rect r, IntPtr d) => { found.Add(r); return true; }, IntPtr.Zero);
            return found;
        }

        public static Win.Rect Hideout(List<Win.Rect> screens, int width, int height)
        {
            var corners = screens.SelectMany(s => new[]
            {
                At(s.Right - Peek, s.Bottom - Peek, width, height), At(s.Left + Peek - width, s.Bottom - Peek, width, height),
                At(s.Right - Peek, s.Top + Peek - height, width, height), At(s.Left + Peek - width, s.Top + Peek - height, width, height)
            });
            return corners.OrderBy(c => screens.Sum(s => Overlap(s, c))).First();
        }

        public static bool Shows(List<Win.Rect> screens, Win.Rect window)
        {
            return screens.Any(s => Math.Min(s.Right, window.Right) - Math.Max(s.Left, window.Left) >= Grip && Math.Min(s.Bottom, window.Bottom) - Math.Max(s.Top, window.Top) >= Grip);
        }

        public static Win.Rect At(int left, int top, int width, int height)
        {
            return new Win.Rect { Left = left, Top = top, Right = left + width, Bottom = top + height };
        }

        public static long Overlap(Win.Rect a, Win.Rect b)
        {
            long wide = Math.Min(a.Right, b.Right) - Math.Max(a.Left, b.Left), high = Math.Min(a.Bottom, b.Bottom) - Math.Max(a.Top, b.Top);
            return wide > 0 && high > 0 ? wide * high : 0;
        }
    }

    // UI Automation parle en pixels réels : sans ce réglage, Windows convertirait nos positions sur un écran agrandi.
    public sealed class RealPixels : IDisposable
    {
        [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

        readonly IntPtr previous;

        public RealPixels()
        {
            try { previous = SetThreadDpiAwarenessContext(new IntPtr(-4)); }
            catch (EntryPointNotFoundException) { }
        }

        public void Dispose()
        {
            if (previous != IntPtr.Zero) SetThreadDpiAwarenessContext(previous);
        }
    }
}
