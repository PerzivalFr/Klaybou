using System;
using System.IO;
using System.Net;
using System.Text.RegularExpressions;
using System.Threading;

namespace Klaybou
{
    public static class Updates
    {
        public const string Current = "1.3";
        public static string Feed = "https://api.github.com/repos/PerzivalFr/Klaybou/releases/latest";
        const string Page = "https://github.com/PerzivalFr/Klaybou/releases/latest";
        const int LongestAnswer = 1 << 20;

        static DateTime next;
        static volatile string latest = "";

        public static string Newer { get { return Settings.Updates && IsNewer(latest, Current) ? latest : ""; } }

        public static bool IsNewer(string found, string than)
        {
            Version a, b;
            return Version.TryParse(found, out a) && Version.TryParse(than, out b) && a > b;
        }

        public static void Open() { Ui.Browse(Page); }

        public static void Look()
        {
            if (!Settings.Updates || DateTime.UtcNow < next) return;
            next = DateTime.UtcNow.AddHours(1);
            ThreadPool.QueueUserWorkItem(_ => Fetch());
        }

        static void Fetch()
        {
            try
            {
                ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
                var request = (HttpWebRequest)WebRequest.Create(Feed);
                request.UserAgent = "Klaybou";
                request.Timeout = request.ReadWriteTimeout = 8000;
                using (var response = request.GetResponse())
                using (var reader = new StreamReader(response.GetResponseStream()))
                {
                    var text = new char[LongestAnswer];
                    var found = Json.Text(Json.Parse(new string(text, 0, reader.ReadBlock(text, 0, text.Length))), "tag_name").TrimStart('v');
                    if (Regex.IsMatch(found, @"^\d+(\.\d+){1,3}$")) latest = found;
                }
                next = DateTime.UtcNow.AddDays(1);
            }
            // Sans internet ou avec une réponse illisible, il réessaie dans une heure.
            catch (Exception) { }
        }
    }
}
