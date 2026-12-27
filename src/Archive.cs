using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading;

namespace Klaybou
{
    // Garde sur le disque ce qui a déjà été lu : relire toutes les transcriptions peut prendre plus de dix secondes.
    public class Archive
    {
        public const string File = "sessions.dat";
        const string Version = "klaybou-2";
        const int Block = 1 << 20;

        static readonly byte[] Assistant = Bytes("\"type\":\"assistant\""), Counted = Bytes("\"usage\":{"), Written = Bytes("\"output_tokens\":"), Message = Bytes("\"message\":{"), Id = Bytes("\"id\":\""),
            Chosen = Bytes("\"type\":\"custom-title\""), Guessed = Bytes("\"type\":\"ai-title\"");

        class Source
        {
            public string Path, Session;
            public long Position;
        }

        class Name
        {
            public string Text = "";
            public int Rank;
        }

        class Entry
        {
            public int Day, Session, Model;
            public Usage Usage;
        }

        readonly string root, file;
        readonly Dictionary<string, Source> sources = new Dictionary<string, Source>();
        readonly Dictionary<ulong, Entry> entries = new Dictionary<ulong, Entry>();
        readonly Dictionary<string, Name> names = new Dictionary<string, Name>();
        readonly List<string> sessions = new List<string>(), models = new List<string>();
        readonly Dictionary<string, int> sessionRanks = new Dictionary<string, int>(), modelRanks = new Dictionary<string, int>();
        bool changed;

        public Archive(string home, string file)
        {
            root = TokenCounter.Root(home);
            this.file = file;
            Load();
        }

        public void Poll(Action<double> progress)
        {
            if (!Directory.Exists(root)) return;
            var waiting = new Queue<FileInfo>(TokenCounter.Files(root, DateTime.MinValue).Where(IsNew).OrderByDescending(f => f.LastWriteTimeUtc));
            if (waiting.Count == 0) return;

            long total = waiting.Sum(f => f.Length), done = 0;
            Exception failure = null;
            ThreadStart work = () =>
            {
                var buffer = new byte[Block];
                try
                {
                    while (true)
                    {
                        FileInfo next;
                        lock (waiting)
                        {
                            if (waiting.Count == 0 || failure != null) return;
                            next = waiting.Dequeue();
                        }
                        try { Read(next, ref buffer, read => progress(Math.Min(1, (double)Interlocked.Add(ref done, read) / total))); }
                        catch (IOException) { }
                        catch (UnauthorizedAccessException) { }
                    }
                }
                catch (Exception e) { failure = e; }
            };
            var readers = Enumerable.Range(0, Math.Min(waiting.Count, Math.Max(1, Math.Min(4, Environment.ProcessorCount / 4)))).Select(_ => new Thread(work) { IsBackground = true, Priority = ThreadPriority.BelowNormal }).ToList();
            foreach (var reader in readers) reader.Start();
            foreach (var reader in readers) reader.Join();
            if (failure != null) throw new InvalidOperationException(failure.Message, failure);
        }

        bool IsNew(FileInfo found)
        {
            Source source;
            return found.Length > 0 && (!sources.TryGetValue(Relative(found), out source) || source.Position != found.Length);
        }

        string Relative(FileInfo found) { return found.FullName.Substring(root.Length + 1); }

        void Read(FileInfo found, ref byte[] buffer, Action<long> advance)
        {
            Source source;
            var path = Relative(found);
            lock (sources) if (!sources.TryGetValue(path, out source)) sources[path] = source = new Source { Path = path, Session = TokenCounter.SessionOf(found) };
            using (var stream = new FileStream(found.FullName, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete, 1))
            {
                if (stream.Length < source.Position) source.Position = 0;
                stream.Seek(source.Position, SeekOrigin.Begin);
                advance(source.Position);
                var held = 0;
                for (int read; (read = stream.Read(buffer, held, buffer.Length - held)) > 0;)
                {
                    var limit = held + read;
                    var from = 0;
                    for (int end, look = held; (end = Array.IndexOf(buffer, (byte)'\n', look, limit - look)) >= 0; look = from = end + 1) Line(buffer, from, end, source.Session);
                    source.Position += from;
                    held = limit - from;
                    Buffer.BlockCopy(buffer, from, buffer, 0, held);
                    if (held == buffer.Length) Array.Resize(ref buffer, buffer.Length * 2);
                    advance(read);
                }
            }
            lock (entries) changed = true;
        }

        void Line(byte[] line, int from, int to, string session)
        {
            if (to - from < 4096 && (Find(line, from, to, Chosen) >= 0 || Find(line, from, to, Guessed) >= 0)) Title(Encoding.UTF8.GetString(line, from, to - from), session);
            if (Find(line, from, to, Assistant) < 0 || Find(line, from, to, Counted) < 0 || IsKnown(line, from, to)) return;

            var spent = Spent.From(Encoding.UTF8.GetString(line, from, to - from));
            if (spent == null || spent.Usage.All == 0) return;
            if (spent.Session == "") spent.Session = session;
            var bytes = Bytes(spent.Id);
            var key = Hash(bytes, 0, bytes.Length);
            lock (entries)
            {
                Entry known;
                if (!entries.TryGetValue(key, out known)) entries[key] = new Entry { Day = DayNumber(spent.At.ToLocalTime()), Session = Rank(spent.Session, sessions, sessionRanks), Model = Rank(spent.Model, models, modelRanks), Usage = spent.Usage };
                else if (spent.Usage.Written > known.Usage.Written) known.Usage = spent.Usage;
                if (spent.Folder != "") Call(spent.Session, spent.Folder.Split('/', '\\').LastOrDefault(part => part != "") ?? "", 1);
            }
        }

        // La même réponse est écrite plusieurs fois, et recopiée quand une session reprend : l'analyse complète ne sert qu'une fois.
        bool IsKnown(byte[] line, int from, int to)
        {
            var at = Find(line, from, to, Message);
            if (at < 0 || (at = Find(line, at, to, Id)) < 0) return false;
            at += Id.Length;
            var end = Array.IndexOf(line, (byte)'"', at, to - at);
            var usage = Find(line, from, to, Counted);
            var written = Find(line, usage, to, Written);
            if (end < 0 || written < 0) return false;
            long tokens = 0;
            for (var i = written + Written.Length; i < to && line[i] >= '0' && line[i] <= '9'; i++) tokens = tokens * 10 + line[i] - '0';
            lock (entries)
            {
                Entry known;
                return entries.TryGetValue(Hash(line, at, end), out known) && known.Usage.Written == tokens;
            }
        }

        void Title(string line, string session)
        {
            Dictionary<string, object> entry;
            try { entry = Json.Parse(line); }
            catch (ArgumentException) { return; }
            catch (InvalidOperationException) { return; }
            var chosen = Json.Text(entry, "type") == "custom-title";
            var text = Json.Text(entry, chosen ? "customTitle" : "aiTitle");
            if (text != "" && Json.Text(entry, "sessionId") == session) lock (entries) Call(session, text, chosen ? 3 : 2);
        }

        void Call(string session, string text, int rank)
        {
            Name name;
            if (!names.TryGetValue(session, out name)) names[session] = name = new Name();
            if (rank < name.Rank || rank == 1 && name.Rank == 1) return;
            name.Text = text;
            name.Rank = rank;
        }

        static int Rank(string text, List<string> all, Dictionary<string, int> ranks)
        {
            int rank;
            if (ranks.TryGetValue(text, out rank)) return rank;
            all.Add(text);
            return ranks[text] = all.Count - 1;
        }

        public Ledger Since(DateTime from)
        {
            var ledger = new Ledger();
            var byName = new Dictionary<string, long>();
            var costs = ledger.SessionCosts;
            var first = DayNumber(from);
            foreach (var group in entries.Values.Where(e => e.Day >= first).GroupBy(e => new { e.Day, e.Model, e.Session }))
            {
                var sum = new Usage();
                foreach (var entry in group) sum.Add(entry.Usage);
                ledger.Add(models[group.Key.Model], sum);
                ledger.Add(Epoch.AddDays(group.Key.Day), sum.All);
                // Une session reprise change parfois d'identifiant, mais garde son titre.
                var name = NameOf(sessions[group.Key.Session]);
                long tokens;
                byName.TryGetValue(name, out tokens);
                byName[name] = tokens + sum.All;
                double cost;
                costs.TryGetValue(name, out cost);
                costs[name] = cost + sum.Cost;
            }
            ledger.Sessions = byName.OrderByDescending(s => s.Value).ToList();
            return ledger;
        }

        string NameOf(string session)
        {
            Name name;
            return names.TryGetValue(session, out name) && name.Text != "" ? name.Text : Say.It("Session sans nom");
        }

        static readonly DateTime Epoch = new DateTime(2020, 1, 1);

        static int DayNumber(DateTime day) { return (int)Math.Floor((day - Epoch).TotalDays); }

        static byte[] Bytes(string text) { return Encoding.UTF8.GetBytes(text); }

        static ulong Hash(byte[] text, int from, int to)
        {
            var hash = 14695981039346656037UL;
            for (var i = from; i < to; i++) hash = unchecked((hash ^ text[i]) * 1099511628211UL);
            return hash;
        }

        static readonly Dictionary<byte[], int[]> Jumps = new[] { Assistant, Counted, Written, Message, Id, Chosen, Guessed }.ToDictionary(n => n, n =>
        {
            var jumps = Enumerable.Repeat(n.Length, 256).ToArray();
            for (var i = 0; i < n.Length - 1; i++) jumps[n[i]] = n.Length - 1 - i;
            return jumps;
        });

        static int Find(byte[] text, int from, int to, byte[] needle)
        {
            var jumps = Jumps[needle];
            var last = needle.Length - 1;
            for (var at = from; at + last < to; at += jumps[text[at + last]])
            {
                var i = last;
                while (i >= 0 && text[at + i] == needle[i]) i--;
                if (i < 0) return at;
            }
            return -1;
        }

        void Load()
        {
            try
            {
                using (var reader = new BinaryReader(new BufferedStream(System.IO.File.OpenRead(file), Block)))
                {
                    if (reader.ReadString() != Version || reader.ReadString() != root) return;
                    for (var left = reader.ReadInt32(); left > 0; left--)
                    {
                        var source = new Source { Path = reader.ReadString(), Session = reader.ReadString(), Position = reader.ReadInt64() };
                        sources[source.Path] = source;
                    }
                    for (var left = reader.ReadInt32(); left > 0; left--) names[reader.ReadString()] = new Name { Text = reader.ReadString(), Rank = reader.ReadInt32() };
                    for (var left = reader.ReadInt32(); left > 0; left--) Rank(reader.ReadString(), sessions, sessionRanks);
                    for (var left = reader.ReadInt32(); left > 0; left--) Rank(reader.ReadString(), models, modelRanks);
                    for (var left = reader.ReadInt32(); left > 0; left--)
                    {
                        var key = reader.ReadUInt64();
                        var entry = new Entry { Day = reader.ReadInt32(), Session = reader.ReadInt32(), Model = reader.ReadInt32(), Usage = new Usage { Read = reader.ReadInt64(), Written = reader.ReadInt64(), Cached = reader.ReadInt64(), Cost = reader.ReadDouble() } };
                        if (entry.Session < 0 || entry.Session >= sessions.Count || entry.Model < 0 || entry.Model >= models.Count) throw new IOException();
                        entries[key] = entry;
                    }
                    if (reader.ReadString() != Version) throw new IOException();
                    return;
                }
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
            catch (ArgumentException) { }
            catch (FormatException) { }
            sources.Clear();
            entries.Clear();
            names.Clear();
            sessions.Clear();
            models.Clear();
            sessionRanks.Clear();
            modelRanks.Clear();
        }

        public void Save()
        {
            if (!changed) return;
            try
            {
                Directory.CreateDirectory(Path.GetDirectoryName(file));
                var draft = file + ".tmp";
                using (var writer = new BinaryWriter(new BufferedStream(System.IO.File.Create(draft), Block)))
                {
                    writer.Write(Version);
                    writer.Write(root);
                    writer.Write(sources.Count);
                    foreach (var source in sources.Values) { writer.Write(source.Path); writer.Write(source.Session); writer.Write(source.Position); }
                    writer.Write(names.Count);
                    foreach (var name in names) { writer.Write(name.Key); writer.Write(name.Value.Text); writer.Write(name.Value.Rank); }
                    foreach (var list in new[] { sessions, models })
                    {
                        writer.Write(list.Count);
                        foreach (var text in list) writer.Write(text);
                    }
                    writer.Write(entries.Count);
                    foreach (var entry in entries)
                    {
                        writer.Write(entry.Key);
                        writer.Write(entry.Value.Day);
                        writer.Write(entry.Value.Session);
                        writer.Write(entry.Value.Model);
                        writer.Write(entry.Value.Usage.Read);
                        writer.Write(entry.Value.Usage.Written);
                        writer.Write(entry.Value.Usage.Cached);
                        writer.Write(entry.Value.Usage.Cost);
                    }
                    writer.Write(Version);
                }
                System.IO.File.Delete(file);
                System.IO.File.Move(draft, file);
                changed = false;
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
    }
}
