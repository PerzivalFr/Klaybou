using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Klaybou
{
    // Une ligne par ligne de code, précédée de son signe : « - » retirée, « + » ajoutée, « = » passage inchangé replié.
    public static class Changes
    {
        const int Around = 3, LongestFile = 400000;
        const long MostCompared = 4000000;

        public static List<string> Between(string before, string after)
        {
            var old = Lines(before);
            var now = Lines(after);
            int start = 0, end = 0;
            while (start < old.Length && start < now.Length && old[start] == now[start]) start++;
            while (end < old.Length - start && end < now.Length - start && old[old.Length - 1 - end] == now[now.Length - 1 - end]) end++;

            var all = old.Take(start).Select(l => "  " + l).ToList();
            all.AddRange(Middle(old.Skip(start).Take(old.Length - start - end).ToArray(), now.Skip(start).Take(now.Length - start - end).ToArray()));
            all.AddRange(old.Skip(old.Length - end).Select(l => "  " + l));
            return Folded(all);
        }

        static List<string> Middle(string[] old, string[] now)
        {
            var made = new List<string>();
            int i = 0, j = 0;
            if ((long)old.Length * now.Length <= MostCompared)
            {
                var shared = new int[old.Length + 1, now.Length + 1];
                for (var a = old.Length - 1; a >= 0; a--)
                    for (var b = now.Length - 1; b >= 0; b--)
                        shared[a, b] = old[a] == now[b] ? shared[a + 1, b + 1] + 1 : Math.Max(shared[a + 1, b], shared[a, b + 1]);
                while (i < old.Length && j < now.Length)
                {
                    if (old[i] == now[j]) { made.Add("  " + old[i++]); j++; }
                    else if (shared[i + 1, j] >= shared[i, j + 1]) made.Add("- " + old[i++]);
                    else made.Add("+ " + now[j++]);
                }
            }
            made.AddRange(old.Skip(i).Select(l => "- " + l));
            made.AddRange(now.Skip(j).Select(l => "+ " + l));
            return made;
        }

        static List<string> Folded(List<string> all)
        {
            var kept = new bool[all.Count];
            for (var i = 0; i < all.Count; i++)
                if (all[i][0] != ' ') for (var k = Math.Max(0, i - Around); k <= Math.Min(all.Count - 1, i + Around); k++) kept[k] = true;
            var shown = new List<string>();
            for (var i = 0; i < all.Count; i++)
            {
                if (kept[i]) { shown.Add(all[i]); continue; }
                var from = i;
                while (i + 1 < all.Count && !kept[i + 1]) i++;
                if (i - from < 2) shown.AddRange(all.Skip(from).Take(i - from + 1));
                else shown.Add("= " + string.Format(Say.It("{0} lignes inchangées"), i - from + 1));
            }
            return shown;
        }

        static string[] Lines(string text) { return text == "" ? new string[0] : text.Replace("\r\n", "\n").Split('\n'); }

        // Un chemin réseau ferait sortir une connexion du PC rien qu'en affichant la carte.
        public static string OnDisk(string file)
        {
            try
            {
                if (file.StartsWith(@"\\") || file.StartsWith("//") || !Path.IsPathRooted(file)) return "";
                var found = new FileInfo(file);
                return found.Exists && found.Length <= LongestFile ? File.ReadAllText(file) : "";
            }
            catch (Exception e)
            {
                if (e is IOException || e is UnauthorizedAccessException || e is ArgumentException || e is NotSupportedException || e is System.Security.SecurityException) return "";
                throw;
            }
        }
    }
}
