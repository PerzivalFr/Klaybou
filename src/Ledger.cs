using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;

namespace Klaybou
{
    public class Bars
    {
        public DateTime[] Starts;
        public long[] Amounts;
        public bool ByMonth;

        public long Highest { get { return Amounts.Max(); } }
    }

    public class Ledger
    {
        public readonly Usage Total = new Usage();
        public readonly Dictionary<string, Usage> Models = new Dictionary<string, Usage>();
        public readonly Dictionary<DateTime, long> Days = new Dictionary<DateTime, long>();
        public List<KeyValuePair<string, long>> Sessions = new List<KeyValuePair<string, long>>();
        public Dictionary<string, double> SessionCosts = new Dictionary<string, double>();
        public Usage Today = new Usage();
        public Ledger Week, Month;
        public bool Forgotten;
        public DateTime Since = DateTime.MaxValue;

        public void Add(string model, Usage usage)
        {
            Usage sum;
            if (!Models.TryGetValue(model, out sum)) Models[model] = sum = new Usage();
            sum.Add(usage);
            Total.Add(usage);
        }

        public void Add(DateTime day, long tokens)
        {
            Days[day] = On(day) + tokens;
            if (tokens > 0 && day < Since) Since = day;
        }

        public void Add(Ledger later)
        {
            foreach (var model in later.Models) Add(model.Key, model.Value);
            foreach (var day in later.Days) Add(day.Key, day.Value);
        }

        public long On(DateTime day)
        {
            long tokens;
            return Days.TryGetValue(day, out tokens) ? tokens : 0;
        }

        const int MostMonths = 36;

        public Ledger Of(int days) { return days == 7 ? Week : days == 30 ? Month : this; }

        public Bars Chart(int days, DateTime today)
        {
            var shown = Of(days);
            var firstMonth = StartOf(Since);
            var byMonth = days == 0 && firstMonth.AddMonths(1) < StartOf(today);
            var months = Math.Min(MostMonths, (today.Year - firstMonth.Year) * 12 + today.Month - firstMonth.Month + 1);
            var starts = byMonth ? Enumerable.Range(1 - months, months).Select(i => StartOf(today).AddMonths(i)).ToArray() : Enumerable.Range(0, days == 7 ? 7 : 30).Reverse().Select(back => today.AddDays(-back)).ToArray();
            return new Bars { Starts = starts, ByMonth = byMonth, Amounts = starts.Select(start => byMonth ? shown.Days.Where(d => StartOf(d.Key) == start).Sum(d => d.Value) : shown.On(start)).ToArray() };
        }

        static DateTime StartOf(DateTime day) { return new DateTime(day.Year, day.Month, 1); }

        public static string Nickname(string model)
        {
            var words = model.Split('-').Where(w => w != "claude" && w != "" && !(w.Length > 5 && w.All(char.IsDigit))).ToList();
            var family = string.Join(" ", words.Where(w => !w.All(char.IsDigit)).Select(w => char.ToUpperInvariant(w[0]) + w.Substring(1)));
            return (family + " " + string.Join(".", words.Where(w => w.All(char.IsDigit)))).Trim();
        }
    }

    // Claude Code efface les vieilles transcriptions mais garde les totaux de chaque jour dans stats-cache.json.
    public class Bookkeeper
    {
        readonly string home, history;
        readonly object counting = new object();
        Archive archive;

        public Bookkeeper(string home)
        {
            this.home = home;
            history = Path.Combine(home, "stats-cache.json");
        }

        public Ledger Count(DateTime today, Action<double> progress)
        {
            lock (counting)
            {
                if (archive == null) archive = new Archive(home, Path.Combine(Setup.Data, Archive.File));
                archive.Poll(progress);
                archive.Save();

                DateTime from;
                var known = archive.Since(DateTime.MinValue);
                var ledger = Past(out from);
                if (ledger == null) ledger = known;
                else
                {
                    Estimate(ledger, known);
                    ledger.Add(archive.Since(from));
                    ledger.Sessions = known.Sessions;
                    ledger.SessionCosts = known.SessionCosts;
                    ledger.Forgotten = known.Total.All < ledger.Total.All * 0.98;
                }
                ledger.Today = archive.Since(today).Total;
                ledger.Week = archive.Since(today.AddDays(-6));
                ledger.Month = archive.Since(today.AddDays(-29));
                return ledger;
            }
        }

        // L'historique ne dit pas combien de temps le cache a été gardé : le coût des jours passés suit le prix moyen constaté dans les transcriptions.
        static void Estimate(Ledger past, Ledger known)
        {
            foreach (var model in past.Models)
            {
                Usage seen;
                var spent = model.Value;
                spent.Cost = known.Models.TryGetValue(model.Key, out seen) && seen.All > 0 ? seen.Cost / seen.All * spent.All : Prices.Dollars(model.Key, 0, 0, spent.Read, spent.Cached, spent.Written, false, false);
                past.Total.Cost += spent.Cost;
            }
        }

        public void Rest() { lock (counting) archive = null; }

        Ledger Past(out DateTime until)
        {
            until = DateTime.MinValue;
            try
            {
                var stats = Json.Parse(File.ReadAllText(history));
                DateTime last, first;
                if (!Date(Json.Text(stats, "lastComputedDate"), out last)) return null;

                var ledger = new Ledger();
                var models = stats["modelUsage"] as Dictionary<string, object>;
                foreach (var model in models)
                {
                    var spent = (Dictionary<string, object>)model.Value;
                    ledger.Add(model.Key, new Usage { Read = Json.Number(spent, "inputTokens") + Json.Number(spent, "cacheCreationInputTokens"), Written = Json.Number(spent, "outputTokens"), Cached = Json.Number(spent, "cacheReadInputTokens") });
                }
                foreach (Dictionary<string, object> entry in (IEnumerable)stats["dailyModelTokens"])
                {
                    DateTime day;
                    var used = (Dictionary<string, object>)entry["tokensByModel"];
                    if (Date(Json.Text(entry, "date"), out day)) ledger.Add(day, used.Keys.Sum(model => Json.Number(used, model)));
                }
                // D'anciennes versions du fichier comptaient les jours sans le cache : les deux totaux doivent concorder.
                var days = ledger.Days.Values.Sum();
                if (Math.Abs(days - ledger.Total.All) > ledger.Total.All * 0.05) return null;

                if (Date(Json.Text(stats, "firstSessionDate").Split('T')[0], out first) && first < ledger.Since) ledger.Since = first;
                until = last.AddDays(1);
                return ledger;
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
            catch (ArgumentException) { }
            catch (InvalidOperationException) { }
            catch (InvalidCastException) { }
            catch (NullReferenceException) { }
            catch (KeyNotFoundException) { }
            return null;
        }

        static bool Date(string text, out DateTime day) { return DateTime.TryParseExact(text, "yyyy-MM-dd", CultureInfo.InvariantCulture, DateTimeStyles.None, out day); }
    }
}
