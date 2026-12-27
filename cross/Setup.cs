using System;
using System.IO;

namespace Klaybou;

public static class Setup
{
    static readonly string User = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);

    public static string Data = OperatingSystem.IsMacOS() ? Path.Combine(User, "Library", "Application Support", "Klaybou")
        : OperatingSystem.IsWindows() ? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Klaybou")
        : Path.Combine(Folder("XDG_CONFIG_HOME", ".config"), "klaybou");

    public static string Startup = OperatingSystem.IsMacOS() ? Path.Combine(User, "Library", "LaunchAgents", "io.github.klaybou.plist") : Path.Combine(Folder("XDG_CONFIG_HOME", ".config"), "autostart", "klaybou.desktop");

    static string Folder(string variable, string usual)
    {
        var set = Environment.GetEnvironmentVariable(variable);
        return string.IsNullOrEmpty(set) ? Path.Combine(User, usual) : set;
    }

    public static bool StartsWithSystem
    {
        get => File.Exists(Startup);
        set
        {
            if (OperatingSystem.IsWindows()) return;
            if (!value) { File.Delete(Startup); return; }
            Directory.CreateDirectory(Path.GetDirectoryName(Startup));
            File.WriteAllText(Startup, OperatingSystem.IsMacOS() ? LaunchAgent(Environment.ProcessPath) : Desktop(Environment.ProcessPath));
        }
    }

    public static string LaunchAgent(string program) => $"""
        <?xml version="1.0" encoding="UTF-8"?>
        <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
        <plist version="1.0">
        <dict>
          <key>Label</key><string>io.github.klaybou</string>
          <key>ProgramArguments</key><array><string>{System.Security.SecurityElement.Escape(program)}</string></array>
          <key>RunAtLoad</key><true/>
        </dict>
        </plist>
        """ + "\n";

    public static string Desktop(string program) => $"""
        [Desktop Entry]
        Type=Application
        Name=Klaybou
        Exec="{program.Replace("\\", "\\\\").Replace("\"", "\\\"").Replace("`", "\\`").Replace("$", "\\$").Replace("%", "%%")}"
        Terminal=false
        """ + "\n";
}
