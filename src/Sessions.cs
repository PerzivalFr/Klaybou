using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace Klaybou
{
    public enum State { Waiting, Working, Done, Idle }

    public class Session
    {
        public string Id;
        public string Link;
        // Une session lancée hors de l'app s'y ouvre aussi, mais sans appel ni message.
        public string Page;
        public string Name;
        public State State;
        public DateTime Since;
        public string Detail = "";
        public string AskId = "";
        public List<Question> Questions = new List<Question>();
        public Request Request;

        public bool Silent;

        public bool CanTalk { get { return !Silent && (Link != null || Id.StartsWith("demo-")); } }

        public string TurnKey { get { return Id + "|" + Since.Ticks; } }
    }

    public class SessionReader
    {
        static readonly TimeSpan DoneVisibleFor = TimeSpan.FromMinutes(30);
        static readonly DateTime Epoch = new DateTime(1970, 1, 1, 0, 0, 0, DateTimeKind.Utc);

        readonly string home;
        readonly Dictionary<string, Dictionary<string, object>> lastGood = new Dictionary<string, Dictionary<string, object>>();
        readonly Dictionary<string, Transcript> transcripts = new Dictionary<string, Transcript>();
        readonly HashSet<string> seen = new HashSet<string>();

        public SessionReader(string home) { this.home = home; }

        public void MarkSeen(Session s)
        {
            lock (seen) seen.Add(s.TurnKey);
        }

        public List<Session> Read()
        {
            var result = new List<Session>();
            var dir = Path.Combine(home, "sessions");
            if (!Directory.Exists(dir)) return result;

            foreach (var file in Directory.GetFiles(dir, "*.json"))
            {
                var data = ReadState(file);
                if (data == null || !IsAlive(data)) continue;
                var session = Build(data);
                if (session != null) result.Add(session);
            }
            return result.OrderBy(s => s.State).ThenByDescending(s => s.Since).ToList();
        }

        Dictionary<string, object> ReadState(string file)
        {
            try
            {
                lastGood[file] = Json.Parse(Json.ReadShared(file, 0));
            }
            catch (Exception) { }
            Dictionary<string, object> data;
            return lastGood.TryGetValue(file, out data) ? data : null;
        }

        static bool IsAlive(Dictionary<string, object> data)
        {
            try
            {
                using (var p = Process.GetProcessById(Convert.ToInt32(data["pid"])))
                    return Regex.IsMatch(p.ProcessName, "claude|node|bun", RegexOptions.IgnoreCase);
            }
            catch (Exception) { return false; }
        }

        Session Build(Dictionary<string, object> data)
        {
            var id = Json.Text(data, "sessionId");
            if (!Regex.IsMatch(id, @"^[A-Za-z0-9_-]+\z")) return null;

            var host = Json.Text(data, "hostSessionId");
            var remote = Json.Text(data, "bridgeSessionId");
            var status = Json.Text(data, "status");
            var name = Json.Text(data, "name");
            var session = new Session
            {
                Id = id,
                Link = Regex.IsMatch(host, @"^local_[A-Za-z0-9-]+\z") ? "claude://code/continue?session=" + host : null,
                Name = name != "" ? name : Path.GetFileName(Json.Text(data, "cwd")),
                Since = Moment(data, "statusUpdatedAt")
            };
            session.Page = session.Link ?? (Regex.IsMatch(remote, @"^(session|cse)_[A-Za-z0-9]+\z") ? "claude://code/" + remote : null);

            var transcript = TranscriptFor(id);
            if (status == "idle" || status == "")
            {
                var recent = data.ContainsKey("promptedAt") && DateTime.UtcNow - session.Since < DoneVisibleFor;
                bool acknowledged;
                lock (seen) acknowledged = seen.Contains(session.TurnKey);
                session.State = recent && !acknowledged ? State.Done : State.Idle;
                if (session.State == State.Done) session.Detail = transcript.LastText();
                return session;
            }

            var question = transcript.PendingQuestion();
            if (question != null)
            {
                session.State = State.Waiting;
                session.Detail = question;
                session.Questions = transcript.Questions();
                session.AskId = transcript.AskId;
            }
            else if (status == "waiting")
            {
                session.State = State.Waiting;
                session.Detail = transcript.PendingTool() ?? Say.It("Il attend ta réponse.");
                session.Request = transcript.PendingRequest();
                if (session.Request != null) session.AskId = session.Request.Id;
            }
            else session.State = State.Working;
            return session;
        }

        Transcript TranscriptFor(string id)
        {
            Transcript t;
            if (transcripts.TryGetValue(id, out t) && t.Exists) return t;
            string path = null;
            var root = Path.Combine(home, "projects");
            if (Directory.Exists(root))
                path = Directory.GetDirectories(root).Select(d => Path.Combine(d, id + ".jsonl")).FirstOrDefault(File.Exists);
            t = new Transcript(path);
            transcripts[id] = t;
            return t;
        }

        static DateTime Moment(Dictionary<string, object> data, string key)
        {
            object value;
            return data.TryGetValue(key, out value) ? Epoch.AddMilliseconds(Convert.ToDouble(value)) : DateTime.UtcNow;
        }
    }

    public class Transcript
    {
        const int TailBytes = 256 * 1024;
        const int MaxEntries = 30;

        readonly string path;
        DateTime stamp;
        string question;
        string tool;
        string text = "";
        List<Question> questions = new List<Question>();
        List<Request> requests = new List<Request>();

        public string AskId { get; private set; }

        public Transcript(string path) { this.path = path; }

        public bool Exists { get { return path != null && File.Exists(path); } }

        public string PendingQuestion() { Refresh(); return question; }
        public List<Question> Questions() { Refresh(); return questions; }
        public string PendingTool() { Refresh(); return tool; }
        public string LastText() { Refresh(); return text; }

        // L'app demande dans l'ordre où Claude a lancé ses outils ; on les a lus à l'envers.
        public Request PendingRequest()
        {
            Refresh();
            var first = requests.LastOrDefault();
            if (first == null) return null;
            first.Rivals = requests.Where(r => r != first).ToList();
            first.Ambiguous = first.Rivals.Any(r => r.Proofs.SequenceEqual(first.Proofs));
            first.StillAsked = () =>
            {
                var now = new Transcript(path).PendingRequest();
                return now != null && now.Id == first.Id;
            };
            return first;
        }

        void Refresh()
        {
            if (!Exists) return;
            var modified = File.GetLastWriteTimeUtc(path);
            if (modified == stamp) return;
            try
            {
                Parse(Json.ReadShared(path, TailBytes));
                stamp = modified;
            }
            catch (IOException) { }
        }

        void Parse(string tail)
        {
            question = null;
            questions = new List<Question>();
            requests = new List<Request>();
            AskId = "";
            tool = null;
            text = "";
            var answered = new HashSet<string>();
            var lines = tail.Split('\n');
            var read = 0;

            for (var i = lines.Length - 1; i >= 0 && read < MaxEntries; i--)
            {
                var line = lines[i];
                var fromClaude = line.Contains("\"type\":\"assistant\"");
                if (!fromClaude && !line.Contains("\"type\":\"user\"")) continue;

                Dictionary<string, object> entry;
                try { entry = Json.Parse(line); }
                catch (Exception) { continue; }
                read++;

                var type = Json.Text(entry, "type");
                object message;
                if ((type != "assistant" && type != "user") || !entry.TryGetValue("message", out message)) continue;
                var body = message as Dictionary<string, object>;
                if (body == null || !body.ContainsKey("content")) continue;

                var blocks = body["content"] as IEnumerable;
                if (body["content"] is string || blocks == null)
                {
                    if (type == "user" && !entry.ContainsKey("isMeta")) return;
                    continue;
                }

                foreach (var block in blocks.OfType<Dictionary<string, object>>().Reverse())
                {
                    var kind = Json.Text(block, "type");
                    if (kind == "tool_result") answered.Add(Json.Text(block, "tool_use_id"));
                    else if (kind == "tool_use" && !answered.Contains(Json.Text(block, "id"))) Note(block);
                    else if (kind == "text" && type == "assistant" && text == "") text = Clean(Json.Text(block, "text"));
                    else if (kind == "text" && type == "user" && !entry.ContainsKey("isMeta")) return;
                }
            }
        }

        void Note(Dictionary<string, object> block)
        {
            var name = Json.Text(block, "name");
            object raw;
            block.TryGetValue("input", out raw);
            var input = raw as Dictionary<string, object> ?? new Dictionary<string, object>();

            if (name == "ExitPlanMode") question = Say.It("Son plan est prêt, il attend ton accord.");
            else if (name == "AskUserQuestion")
            {
                questions = Question.Read(input);
                AskId = Json.Text(block, "id");
                question = questions.Count > 0 ? Clean(questions[0].Text) : Say.It("Il a une question pour toi.");
            }
            else
            {
                requests.Add(Request.Read(Json.Text(block, "id"), name, input));
                if (tool != null) return;
                var what = new[] { "description", "command", "file_path", "url" }.Select(k => Json.Text(input, k)).FirstOrDefault(v => v != "");
                tool = Say.It("Autorisation demandée : ") + name + (what != null ? " (" + Clean(what) + ")" : "");
            }
        }

        static string Clean(string s)
        {
            s = Regex.Replace(s, @"```.*?(```|$)", " ", RegexOptions.Singleline);
            s = Regex.Replace(s, @"\[([^\]]+)\]\([^)]*\)", "$1");
            s = Regex.Replace(s, @"[*`#]+", "");
            s = Regex.Replace(s, @"\s+", " ").Trim();
            return s.Length > 400 ? s.Substring(0, 400) + "…" : s;
        }
    }

    public static class Demo
    {
        public const double Length = 30;

        public static bool ListOpen(double t) { return t >= 26.5 && t < 29.5; }

        public static List<Session> At(double t)
        {
            var now = DateTime.UtcNow;
            var start = now.AddSeconds(-t);
            var list = new List<Session>
            {
                Make("a", Say.It("Site vitrine"), State.Working, start.AddMinutes(-4), ""),
                Make("b", Say.It("Bot Discord"), State.Working, start.AddMinutes(-12), ""),
                Make("c", Say.It("Serveur Minecraft"), State.Working, start.AddMinutes(-1), ""),
                Make("d", Say.It("Notes de version"), State.Idle, start.AddHours(-3), "")
            };
            if (t >= 3)
                list[2] = Make("c", Say.It("Serveur Minecraft"), State.Done, start.AddSeconds(3), Say.It("Le plugin est installé et les 14 tests passent."));
            if (t >= 10 && t < 22)
                list[1] = Asking(start.AddSeconds(10));
            return list.OrderBy(s => s.State).ThenByDescending(s => s.Since).ToList();
        }

        public static Card CallAt(double t)
        {
            if (t < 15.5 || t >= 25.5) return null;
            var status = t < 17 ? Say.It("J'ouvre l'appel…")
                : t < 22 ? Say.It("Je t'écoute. Dis « c'est bon » pour raccrocher, ou ne dis plus rien.")
                : t < 24 ? Say.It("C'est noté, je raccroche.")
                : Say.It("Appel terminé.");
            var claude = t >= 17.3 && t < 19.6;
            var talking = claude || (t >= 20 && t < 22);
            var level = talking ? 0.35 + 0.35 * Math.Abs(Math.Sin(t * 3.1)) + 0.3 * Math.Abs(Math.Sin(t * 7.7)) : 0;
            return new Card { Kind = CardKind.Call, Session = Asking(DateTime.UtcNow), Status = status, Ended = t >= 24, Level = level, ClaudeTalking = claude, Length = TimeSpan.FromSeconds(Math.Max(0, t - 17)) };
        }

        static Session Asking(DateTime since)
        {
            return Make("b", Say.It("Bot Discord"), State.Waiting, since, Say.It("Je garde l'ancienne commande /help ou je la remplace par le nouveau menu ?"));
        }

        static Session Make(string id, string name, State state, DateTime since, string detail)
        {
            return new Session { Id = "demo-" + id, Name = name, State = state, Since = since, Detail = detail };
        }
    }
}
