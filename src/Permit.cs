using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text;

namespace Klaybou
{
    public class Request
    {
        const int MostShown = 20000;

        public string Id = "", Title = "", About = "", Body = "";

        // Ce que la carte de l'app doit contenir pour qu'on soit sûr de répondre à cette demande-là.
        public List<string> Proofs = new List<string>();

        // Vrai si la preuve est la commande ou l'adresse entière, et pas seulement un nom de fichier.
        public bool Whole;

        public bool Ambiguous;

        public bool Complete { get { return !Ambiguous && Proofs.Count > 0 && Body.Length <= MostShown; } }

        public string Shown { get { return Body.Length <= MostShown ? Body : Body.Substring(0, MostShown) + "…"; } }

        public static Request Read(string id, string tool, Dictionary<string, object> input)
        {
            var request = new Request { Id = id };
            Func<string, string> text = key => Json.Text(input, key);
            if (text("command") != "")
            {
                request.Title = Say.It("Claude veut lancer cette commande");
                request.About = text("description");
                request.Body = text("command");
                request.Proofs.Add(text("command"));
                request.Whole = true;
            }
            else if (text("file_path") != "" || text("notebook_path") != "")
            {
                var file = text("file_path") + text("notebook_path");
                var writes = tool == "Edit" || tool == "Write" || tool == "MultiEdit" || tool == "NotebookEdit";
                request.Title = Say.It(writes ? "Claude veut modifier ce fichier" : "Claude veut lire ce fichier");
                request.About = file;
                request.Body = tool == "Edit" ? Marked("- ", text("old_string")) + "\n" + Marked("+ ", text("new_string")) : writes ? Others(input, "file_path", "notebook_path") : "";
                request.Proofs.Add(file.Split('/', '\\').Last());
            }
            else
            {
                request.Title = string.Format(Say.It("Claude veut utiliser {0}"), Named(tool));
                request.Body = Others(input);
                if (text("url") != "") request.Proofs.Add(text("url"));
                request.Whole = true;
            }
            request.About = Visible(request.About);
            request.Body = Visible(request.Body);
            return request;
        }

        static string Named(string tool)
        {
            var parts = tool.Split(new[] { "__" }, StringSplitOptions.RemoveEmptyEntries);
            return parts.Length > 2 && parts[0] == "mcp" ? parts[parts.Length - 1] + " (" + parts[1] + ")" : tool;
        }

        static string Marked(string mark, string text) { return string.Join("\n", text.Split('\n').Select(l => mark + l)); }

        static string Others(Dictionary<string, object> input, params string[] known)
        {
            var left = input.Where(p => !known.Contains(p.Key)).ToList();
            return left.Count == 1 && left[0].Value is string ? (string)left[0].Value : string.Join("\n", left.Select(p => p.Key + " : " + Flat(p.Value)));
        }

        static string Flat(object value)
        {
            var map = value as IDictionary;
            if (map != null) return "{ " + string.Join(", ", map.Keys.Cast<object>().Select(k => k + " : " + Flat(map[k]))) + " }";
            var list = value as IEnumerable;
            return list != null && !(value is string) ? "[ " + string.Join(", ", list.Cast<object>().Select(Flat)) + " ]" : Convert.ToString(value, CultureInfo.InvariantCulture);
        }

        // Un caractère invisible pourrait cacher ou retourner un bout de commande.
        static string Visible(string text)
        {
            var shown = new StringBuilder();
            foreach (var c in text.Replace("\r\n", "\n"))
            {
                var kind = CharUnicodeInfo.GetUnicodeCategory(c);
                if (c != '\n' && c != '\t' && (kind == UnicodeCategory.Control || kind == UnicodeCategory.Format)) shown.Append("[U+" + ((int)c).ToString("X4") + "]");
                else shown.Append(c);
            }
            return shown.ToString();
        }
    }

    public class Permit
    {
        static readonly TimeSpan TooFast = TimeSpan.FromSeconds(0.8);

        public readonly Session Session;
        public readonly Request Request;
        readonly DateTime shown = DateTime.UtcNow;
        public volatile string Status = "";
        public volatile bool Busy, Sent;

        public Permit(Session session)
        {
            Session = session;
            Request = session.Request;
        }

        public string Key { get { return Request.Id + "|" + Busy + Status; } }

        // La carte peut s'ouvrir sous la souris en plein jeu : ce clic-là ne compte pas.
        public bool Ready { get { return !Busy && !Sent && DateTime.UtcNow - shown > TooFast; } }
    }
}
