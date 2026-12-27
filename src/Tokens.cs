using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace Klaybou
{
    public class Usage
    {
        public long Read, Written, Cached;
        public double Cost;

        public long Fresh { get { return Read + Written; } }

        public long All { get { return Fresh + Cached; } }

        public void Add(Usage other)
        {
            Read += other.Read;
            Written += other.Written;
            Cached += other.Cached;
            Cost += other.Cost;
        }

        public static string Short(long tokens) { return Rounded(tokens, 9.95); }

        public static string Fine(long tokens) { return Rounded(tokens, 99.95); }

        static string[] Units
        {
            get
            {
                switch (Say.Language)
                {
                    case "fr": return new[] { " k", " M", " Md" };
                    case "de": return new[] { " Tsd.", " Mio.", " Mrd." };
                    case "es": return new[] { " mil", " M", " mil M" };
                    case "it": return new[] { " mila", " mln", " mld" };
                    case "pt": return new[] { " mil", " mi", " bi" };
                    case "id": return new[] { " rb", " jt", " M" };
                    case "ja": return new[] { "万", "億", "兆" };
                    case "ko": return new[] { "만", "억", "조" };
                    case "zh": return new[] { "万", "亿", "万亿" };
                    default: return new[] { " k", " M", " B" };
                }
            }
        }

        static string Rounded(long tokens, double decimalBelow)
        {
            var units = Units;
            var ratio = units[0].Length == 1 ? 1e4 : 1e3;
            if (tokens < ratio) return tokens.ToString();
            var rank = 0;
            while (rank < 2 && tokens >= Math.Pow(ratio, rank + 2) * 0.9995) rank++;
            var value = tokens / Math.Pow(ratio, rank + 1);
            return value.ToString(value < decimalBelow ? "0.#" : "#,0", Say.Culture) + units[rank];
        }
    }

    public class Spent
    {
        public string Id, Session, Model, Folder;
        public DateTime At;
        public Usage Usage;

        public static Spent From(string line)
        {
            Dictionary<string, object> entry, message, usage;
            try { entry = Json.Parse(line); }
            catch (ArgumentException) { return null; }
            catch (InvalidOperationException) { return null; }
            if (Json.Text(entry, "type") != "assistant" || (message = Part(entry, "message")) == null || (usage = Part(message, "usage")) == null) return null;
            var at = Moment(Json.Text(entry, "timestamp"));
            var id = Json.Text(message, "id");
            if (at == null || id == "") return null;
            var model = Json.Text(message, "model");
            long input = Json.Number(usage, "input_tokens"), stored = Json.Number(usage, "cache_creation_input_tokens"), written = Json.Number(usage, "output_tokens"), cached = Json.Number(usage, "cache_read_input_tokens");
            var split = Part(usage, "cache_creation");
            var kept = split == null ? 0 : Math.Min(stored, Json.Number(split, "ephemeral_1h_input_tokens"));
            return new Spent
            {
                Id = id, Session = Json.Text(entry, "sessionId"), Model = model, Folder = Json.Text(entry, "cwd"), At = at.Value,
                Usage = new Usage { Read = input + stored, Written = written, Cached = cached, Cost = Prices.Dollars(model, input, stored - kept, kept, cached, written, Json.Text(usage, "speed") == "fast", Json.Text(usage, "inference_geo") == "us") }
            };
        }

        static Dictionary<string, object> Part(Dictionary<string, object> from, string key)
        {
            object value;
            return from.TryGetValue(key, out value) ? value as Dictionary<string, object> : null;
        }

        public static DateTime? Moment(string stamp)
        {
            DateTime at;
            return DateTime.TryParse(stamp, CultureInfo.InvariantCulture, DateTimeStyles.AdjustToUniversal | DateTimeStyles.AssumeUniversal, out at) ? at : (DateTime?)null;
        }
    }

    public class TokenCounter
    {
        class Source
        {
            public string Session;
            public long Position;
        }

        static readonly Regex Stamp = new Regex("\"timestamp\":\"([0-9T:.-]+Z)\"");

        readonly string root;
        readonly Dictionary<string, Source> sources = new Dictionary<string, Source>();
        readonly Dictionary<string, Spent> replies = new Dictionary<string, Spent>();
        Dictionary<string, Usage> bySession = new Dictionary<string, Usage>();
        DateTime day = DateTime.MaxValue;

        public Usage Today { get; private set; }

        public TokenCounter(string home)
        {
            root = Root(home);
            Today = new Usage();
        }

        // Les sous-agents dépassent souvent 260 caractères ; Windows n'accepte ces chemins qu'avec ce préfixe.
        public static string Root(string home)
        {
            var path = Path.Combine(home, "projects");
            return Path.DirectorySeparatorChar == '\\' && !path.StartsWith(@"\\") ? @"\\?\" + Path.GetFullPath(path) : path;
        }

        public Usage Of(string session)
        {
            Usage usage;
            return bySession.TryGetValue(session, out usage) ? usage : null;
        }

        public void Each(Action<DateTime, string, Usage> visit)
        {
            foreach (var reply in replies.Values) if (reply.Usage.All > 0) visit(reply.At, reply.Model, reply.Usage);
        }

        public void Poll() { Poll(DateTime.Now.Date); }

        public void Poll(DateTime from)
        {
            if (from != day)
            {
                day = from;
                sources.Clear();
                replies.Clear();
            }
            if (!Directory.Exists(root)) return;
            var since = day.ToUniversalTime();
            foreach (var file in Files(root, since))
            {
                try { Read(file, since); }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
            }

            var total = new Usage();
            var split = new Dictionary<string, Usage>();
            foreach (var reply in replies.Values)
            {
                total.Add(reply.Usage);
                Usage sum;
                if (!split.TryGetValue(reply.Session, out sum)) split[reply.Session] = sum = new Usage();
                sum.Add(reply.Usage);
            }
            Today = total;
            bySession = split;
        }

        public static IEnumerable<FileInfo> Files(string root, DateTime since)
        {
            foreach (var project in new DirectoryInfo(root).GetDirectories())
            {
                foreach (var file in project.GetFiles("*.jsonl")) if (file.LastWriteTimeUtc >= since) yield return file;
                foreach (var session in project.GetDirectories())
                {
                    var helpers = new DirectoryInfo(Path.Combine(session.FullName, "subagents"));
                    if (!helpers.Exists) continue;
                    foreach (var file in helpers.GetFiles("*.jsonl", SearchOption.AllDirectories)) if (file.LastWriteTimeUtc >= since) yield return file;
                }
            }
        }

        public static string SessionOf(FileInfo file)
        {
            for (var folder = file.Directory; folder != null; folder = folder.Parent) if (folder.Name == "subagents" && folder.Parent != null) return folder.Parent.Name;
            return Path.GetFileNameWithoutExtension(file.Name);
        }

        void Read(FileInfo file, DateTime since)
        {
            using (var stream = new FileStream(file.FullName, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete, 1 << 16))
            {
                Source source;
                if (!sources.TryGetValue(file.FullName, out source)) sources[file.FullName] = source = new Source { Session = SessionOf(file), Position = Start(stream, since) };
                if (stream.Length < source.Position) source.Position = 0;
                stream.Seek(source.Position, SeekOrigin.Begin);
                foreach (var line in Lines(stream, source)) Count(line, source.Session, since);
            }
        }

        // Les transcriptions dépassent parfois 1 Go : on cherche le début de la journée par dichotomie au lieu de tout lire.
        static long Start(FileStream stream, DateTime since)
        {
            long low = 0, high = stream.Length;
            while (high - low > 1 << 20)
            {
                var middle = low + (high - low) / 2;
                var stamp = StampAfter(stream, middle, high);
                if (stamp == null || stamp.Value >= since) high = middle;
                else low = middle;
            }
            return LineAfter(stream, low);
        }

        static DateTime? StampAfter(FileStream stream, long position, long limit)
        {
            stream.Seek(position, SeekOrigin.Begin);
            var buffer = new byte[1 << 18];
            var tail = "";
            while (stream.Position < limit)
            {
                var read = stream.Read(buffer, 0, buffer.Length);
                if (read == 0) break;
                var text = tail + Encoding.ASCII.GetString(buffer, 0, read);
                var match = Stamp.Match(text);
                if (match.Success) return Spent.Moment(match.Groups[1].Value);
                tail = text.Substring(Math.Max(0, text.Length - 64));
            }
            return null;
        }

        static long LineAfter(FileStream stream, long position)
        {
            if (position == 0) return 0;
            stream.Seek(position, SeekOrigin.Begin);
            for (int b; (b = stream.ReadByte()) >= 0;) if (b == '\n') return stream.Position;
            return stream.Length;
        }

        static IEnumerable<string> Lines(FileStream stream, Source source)
        {
            var line = new MemoryStream();
            var buffer = new byte[1 << 16];
            for (int read; (read = stream.Read(buffer, 0, buffer.Length)) > 0;)
            {
                var from = 0;
                for (int end; (end = Array.IndexOf(buffer, (byte)'\n', from, read - from)) >= 0; from = end + 1)
                {
                    line.Write(buffer, from, end - from);
                    source.Position += line.Length + 1;
                    if (line.Length > 0) yield return Encoding.UTF8.GetString(line.GetBuffer(), 0, (int)line.Length);
                    line.SetLength(0);
                }
                line.Write(buffer, from, read - from);
            }
        }

        void Count(string line, string session, DateTime since)
        {
            if (!line.Contains("\"type\":\"assistant\"") || !line.Contains("\"usage\"")) return;
            var spent = Spent.From(line);
            if (spent == null || spent.At < since) return;
            if (spent.Session == "") spent.Session = session;
            Spent known;
            if (!replies.TryGetValue(spent.Id, out known)) replies[spent.Id] = spent;
            else if (spent.Usage.Written > known.Usage.Written) known.Usage = spent.Usage;
        }
    }
}
