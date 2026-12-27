using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;

namespace Klaybou
{
    public class Tail
    {
        readonly string path;
        long position;

        public Tail(string home, string sessionId)
        {
            var root = Path.Combine(home, "projects");
            if (Directory.Exists(root)) path = Directory.GetDirectories(root).Select(d => Path.Combine(d, sessionId + ".jsonl")).FirstOrDefault(File.Exists);
            if (path != null) position = new FileInfo(path).Length;
        }

        public IEnumerable<string> NewLines()
        {
            if (path == null) yield break;
            byte[] fresh;
            using (var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
            {
                if (stream.Length <= position) yield break;
                stream.Seek(position, SeekOrigin.Begin);
                fresh = new byte[stream.Length - position];
                var read = 0;
                for (int n; read < fresh.Length && (n = stream.Read(fresh, read, fresh.Length - read)) > 0;) read += n;
            }
            var end = Array.LastIndexOf(fresh, (byte)'\n') + 1;
            position += end;
            foreach (var line in Encoding.UTF8.GetString(fresh, 0, end).Split('\n')) if (line.Length > 2) yield return line;
        }
    }

    public class Spoken
    {
        public bool ByUser;
        public string Text;
        public DateTime At;
    }

    public class Subtitles
    {
        const string User = "User (voice): ", Claude = "Claude (voice): ";

        readonly Tail tail;

        public Subtitles(string home, string sessionId) { tail = new Tail(home, sessionId); }

        public List<Spoken> Poll()
        {
            var said = new List<Spoken>();
            try
            {
                foreach (var line in tail.NewLines()) if (line.Contains("\"voice_call_talk\"")) Read(line, said);
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
            return said;
        }

        static void Read(string line, List<Spoken> said)
        {
            Dictionary<string, object> entry;
            try { entry = Json.Parse(line); }
            catch (ArgumentException) { return; }
            catch (InvalidOperationException) { return; }
            object origin;
            if (Json.Text(entry, "subtype") != "voice_call_talk" || !entry.TryGetValue("origin", out origin) || !(origin is Dictionary<string, object>)) return;
            DateTime at;
            if (!DateTime.TryParse(Json.Text((Dictionary<string, object>)origin, "saidAt"), CultureInfo.InvariantCulture, DateTimeStyles.AdjustToUniversal | DateTimeStyles.AssumeUniversal, out at)) return;
            foreach (var part in Json.Text(entry, "content").Split('\n'))
            {
                if (part.StartsWith(User, StringComparison.Ordinal)) said.Add(new Spoken { ByUser = true, Text = part.Substring(User.Length), At = at });
                else if (part.StartsWith(Claude, StringComparison.Ordinal)) said.Add(new Spoken { Text = part.Substring(Claude.Length), At = at });
            }
        }
    }

    public enum Order { None, CloseItem, HangUp }

    // La même phrase peut arriver deux fois, par le micro puis par la transcription : une seule doit compter.
    public class Orders
    {
        static readonly TimeSpan Echo = TimeSpan.FromSeconds(4), Stale = TimeSpan.FromSeconds(10);

        DateTime handled = DateTime.MinValue;

        public void Handled(DateTime at) { handled = at; }

        public bool Repeats(DateTime saidAt) { return handled != DateTime.MinValue && saidAt < handled + Echo; }

        public Order Judge(Spoken said, DateTime now, bool itemOpen)
        {
            if (!said.ByUser || now - said.At > Stale || Repeats(said.At) && !Phrases.AnyHangUp(said.Text)) return Order.None;
            if (itemOpen && Phrases.AnyItemOk(said.Text)) return Order.CloseItem;
            return Phrases.AnyGoodbye(said.Text) ? Order.HangUp : Order.None;
        }
    }
}
