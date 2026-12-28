using System;
using System.Runtime.InteropServices;

namespace Klaybou;

// Sous KDE, un jeu en plein écran passe devant tout, même un « dock », sauf les notifications critiques.
static class Foremost
{
    const int Atom = 4, Hints = 35, InputHint = 1, Replace = 0;

    [DllImport("libX11.so.6")] static extern IntPtr XOpenDisplay(string name);
    [DllImport("libX11.so.6")] static extern int XCloseDisplay(IntPtr display);
    [DllImport("libX11.so.6")] static extern IntPtr XInternAtom(IntPtr display, string name, bool existing);
    [DllImport("libX11.so.6")] static extern int XChangeProperty(IntPtr display, IntPtr window, nint property, nint type, int format, int mode, IntPtr[] data, int count);

    // Le bureau ne lit ce type qu'à l'ouverture de la fenêtre : il faut l'écrire avant.
    public static void Make(Window window)
    {
        if (window.TryGetPlatformHandle() is not { HandleDescriptor: "XID" } handle) return;
        var display = XOpenDisplay(null);
        if (display == IntPtr.Zero) return;
        var types = new[] { XInternAtom(display, "_KDE_NET_WM_WINDOW_TYPE_CRITICAL_NOTIFICATION", false), XInternAtom(display, "_NET_WM_WINDOW_TYPE_DOCK", false) };
        XChangeProperty(display, handle.Handle, XInternAtom(display, "_NET_WM_WINDOW_TYPE", false), Atom, 32, Replace, types, types.Length);
        // Un clic sur Klaybou ne doit pas prendre le clavier au jeu : certains se réduisent quand ils le perdent.
        var hints = new IntPtr[9];
        hints[0] = InputHint;
        XChangeProperty(display, handle.Handle, Hints, Hints, 32, Replace, hints, hints.Length);
        XCloseDisplay(display);
    }
}
