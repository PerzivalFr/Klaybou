using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Windows.Media.Imaging;

namespace Klaybou
{
    public enum SharedKind { Image, Code, File }

    public class Shared
    {
        public SharedKind Kind;
        public string Title = "", Path, Code;
        public BitmapSource Picture;
        public readonly string Id = Guid.NewGuid().ToString("N");
    }

    public class Feed
    {
        const int MaxCode = 20000, MaxPictureWidth = 1600;
        static readonly string[] Pictures = { ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".webp" };

        public readonly string SessionId;
        readonly Tail tail;
        readonly HashSet<string> captures = new HashSet<string>();

        public Feed(string home, string sessionId)
        {
            SessionId = sessionId;
            tail = new Tail(home, sessionId);
        }

        public List<Shared> Poll()
        {
            var found = new List<Shared>();
            foreach (var line in tail.NewLines())
            {
                if (!line.Contains("\"type\":\"assistant\"") && !line.Contains("\"type\":\"user\"")) continue;
                try { Read(Json.Parse(line), found); }
                catch (ArgumentException) { }
                catch (InvalidOperationException) { }
            }
            return found;
        }

        void Read(Dictionary<string, object> entry, List<Shared> found)
        {
            object message, content;
            if (!entry.TryGetValue("message", out message) || !(message is Dictionary<string, object>)) return;
            if (!((Dictionary<string, object>)message).TryGetValue("content", out content) || content is string || !(content is IEnumerable)) return;
            var fromClaude = Json.Text(entry, "type") == "assistant";
            foreach (var block in ((IEnumerable)content).OfType<Dictionary<string, object>>())
            {
                var kind = Json.Text(block, "type");
                if (fromClaude && kind == "text") ReadCode(Json.Text(block, "text"), found);
                else if (fromClaude && kind == "tool_use") ReadTool(block, Json.Text(entry, "cwd"), found);
                else if (kind == "tool_result" && captures.Remove(Json.Text(block, "tool_use_id"))) ReadCapture(block, found);
            }
        }

        static void ReadCode(string text, List<Shared> found)
        {
            foreach (Match m in Regex.Matches(text, @"^[ \t]*```([\w+#.-]*)[^\n]*\n(.*?)^[ \t]*```", RegexOptions.Singleline | RegexOptions.Multiline))
            {
                var code = m.Groups[2].Value.TrimEnd();
                if (code == "") continue;
                if (code.Length > MaxCode) code = code.Substring(0, MaxCode) + "\n…";
                found.Add(new Shared { Kind = SharedKind.Code, Title = m.Groups[1].Value == "" ? "Code" : m.Groups[1].Value, Code = code });
            }
        }

        void ReadTool(Dictionary<string, object> block, string cwd, List<Shared> found)
        {
            var name = Json.Text(block, "name");
            object raw;
            var input = block.TryGetValue("input", out raw) ? raw as Dictionary<string, object> : null;
            if (input == null) return;
            if (name.EndsWith("screenshot", StringComparison.Ordinal) || Json.Text(input, "action") == "screenshot") captures.Add(Json.Text(block, "id"));
            object files;
            if (name != "SendUserFile" || !input.TryGetValue("files", out files) || !(files is IEnumerable)) return;
            foreach (var file in ((IEnumerable)files).OfType<string>())
            {
                string path;
                try { path = Path.GetFullPath(Path.Combine(cwd, file)); }
                catch (ArgumentException) { continue; }
                catch (NotSupportedException) { continue; }
                if (path.StartsWith(@"\\", StringComparison.Ordinal) || !File.Exists(path)) continue;
                var picture = Pictures.Contains(Path.GetExtension(path).ToLowerInvariant()) ? Decode(() => new MemoryStream(File.ReadAllBytes(path))) : null;
                found.Add(new Shared { Kind = picture != null ? SharedKind.Image : SharedKind.File, Title = Path.GetFileName(path), Path = path, Picture = picture });
            }
        }

        static void ReadCapture(Dictionary<string, object> block, List<Shared> found)
        {
            object content, source;
            if (!block.TryGetValue("content", out content) || content is string || !(content is IEnumerable)) return;
            foreach (var part in ((IEnumerable)content).OfType<Dictionary<string, object>>())
            {
                if (Json.Text(part, "type") != "image" || !part.TryGetValue("source", out source) || !(source is Dictionary<string, object>)) continue;
                var data = Json.Text((Dictionary<string, object>)source, "data");
                var picture = data == "" ? null : Decode(() => new MemoryStream(Convert.FromBase64String(data)));
                if (picture != null) found.Add(new Shared { Kind = SharedKind.Image, Title = Say.It("Capture d'écran"), Picture = picture });
            }
        }

        static BitmapSource Decode(Func<Stream> open)
        {
            try
            {
                int width;
                using (var stream = open()) width = BitmapDecoder.Create(stream, BitmapCreateOptions.DelayCreation, BitmapCacheOption.None).Frames[0].PixelWidth;
                using (var stream = open())
                {
                    var image = new BitmapImage();
                    image.BeginInit();
                    image.CacheOption = BitmapCacheOption.OnLoad;
                    if (width > MaxPictureWidth) image.DecodePixelWidth = MaxPictureWidth;
                    image.StreamSource = stream;
                    image.EndInit();
                    image.Freeze();
                    return image;
                }
            }
            catch (Exception) { return null; }
        }
    }
}
