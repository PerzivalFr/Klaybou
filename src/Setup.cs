using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Threading;

namespace Klaybou
{
    public static class Setup
    {
        const string Name = "Klaybou", File = "Klaybou.exe";
        static readonly object Following = new object();
        static readonly string Local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);

        public static string Data = Path.Combine(Local, Name);
        public static string Home = Path.Combine(Local, "Programs", Name);
        public static string Startup = Environment.GetFolderPath(Environment.SpecialFolder.Startup);

        static string Shortcut { get { return Path.Combine(Startup, Name + ".lnk"); } }
        static string Running { get { return Assembly.GetExecutingAssembly().Location; } }

        public static bool StartsWithWindows
        {
            get { return Same(Target(), Running); }
            set
            {
                if (value) Point(Running);
                else System.IO.File.Delete(Shortcut);
            }
        }

        // Windows met parfois plusieurs centaines de millisecondes à ouvrir un raccourci.
        public static void FollowLaunch()
        {
            var worker = new Thread(() =>
            {
                lock (Following)
                {
                    try
                    {
                        var wanted = Settings.Launch != Launch.Never;
                        if (StartsWithWindows != wanted) StartsWithWindows = wanted;
                    }
                    catch (System.Runtime.InteropServices.COMException) { }
                    catch (IOException) { }
                    catch (UnauthorizedAccessException) { }
                }
            });
            worker.SetApartmentState(ApartmentState.STA);
            worker.Start();
        }

        public static bool HasOlderCopy
        {
            get
            {
                var target = Target() ?? Path.Combine(Home, File);
                return !Same(target, Running) && System.IO.File.Exists(target);
            }
        }

        public static bool IsInstalled { get { return StartsWithWindows || Same(Path.Combine(Home, File), Running); } }

        public static string Install()
        {
            var target = Target() ?? Path.Combine(Home, File);
            Directory.CreateDirectory(Path.GetDirectoryName(target));
            CloseOthers(target);
            if (!Same(target, Running)) Copy(Running, target);
            Point(target);
            return target;
        }

        public static void Uninstall()
        {
            if (Settings.Mic != "") Mics.Route("claude", "");
            System.IO.File.Delete(Shortcut);
            foreach (var file in new[] { "settings.txt", "settings.bak", "settings.txt.new", "overlay.log", "overlay.old.log", Archive.File, Archive.File + ".tmp" }) System.IO.File.Delete(Path.Combine(Data, file));
            if (Directory.Exists(Data) && !Directory.EnumerateFileSystemEntries(Data).Any()) Directory.Delete(Data);
            if (!Same(Path.Combine(Home, File), Running)) return;
            Process.Start(new ProcessStartInfo(Path.Combine(Environment.SystemDirectory, "cmd.exe"), "/c ping -n 3 127.0.0.1 >nul & del \"" + Running + "\" & rmdir \"" + Home + "\"") { CreateNoWindow = true, UseShellExecute = false, WorkingDirectory = Environment.SystemDirectory });
        }

        static void CloseOthers(string target)
        {
            using (var self = Process.GetCurrentProcess())
                foreach (var other in Process.GetProcesses())
                    using (other)
                    {
                        if (other.Id == self.Id || other.SessionId != self.SessionId) continue;
                        // Un second téléchargement s'appelle « Klaybou (1).exe » : le nom ne suffit pas.
                        if (other.ProcessName != self.ProcessName && !(other.ProcessName.StartsWith(Name, StringComparison.OrdinalIgnoreCase) && Same(PathOf(other), target))) continue;
                        if (!other.CloseMainWindow() || !other.WaitForExit(3000)) other.Kill();
                        other.WaitForExit(3000);
                    }
        }

        static string PathOf(Process process)
        {
            try { return process.MainModule.FileName; }
            catch (System.ComponentModel.Win32Exception) { return null; }
            catch (InvalidOperationException) { return null; }
        }

        static void Copy(string from, string to)
        {
            for (var attempt = 1; ; attempt++)
            {
                try { System.IO.File.Copy(from, to, true); return; }
                catch (IOException) { if (attempt == 10) throw; }
                Thread.Sleep(200);
            }
        }

        static string Target()
        {
            if (!System.IO.File.Exists(Shortcut)) return null;
            string target = Link().TargetPath;
            return string.IsNullOrEmpty(target) ? null : target;
        }

        static void Point(string target)
        {
            var link = Link();
            link.TargetPath = target;
            link.WorkingDirectory = Path.GetDirectoryName(target);
            link.Save();
        }

        static dynamic Link()
        {
            dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
            return shell.CreateShortcut(Shortcut);
        }

        static bool Same(string a, string b)
        {
            return a != null && string.Equals(Path.GetFullPath(a), Path.GetFullPath(b), StringComparison.OrdinalIgnoreCase);
        }
    }
}
