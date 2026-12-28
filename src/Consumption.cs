using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;

namespace Klaybou
{
    public class ConsumptionWindow : Window
    {
        class Part
        {
            public string Name;
            public long Tokens;
            public double Cost;
        }

        const double Wide = 810, Tall = 680, Side = 270, Inner = 484, ChartHeight = 84, ListHeight = 440, WidestBar = 40, SearchBar = 260;
        const int MostShares = 7;

        readonly Bookkeeper books;
        readonly DispatcherTimer refresh = new DispatcherTimer { Interval = TimeSpan.FromSeconds(15) };
        readonly Beat animation = new Beat();
        static readonly TimeSpan ShortestSearch = TimeSpan.FromSeconds(1.4);
        readonly TextBlock waiting = Note(Say.It("Je compte tes tokens…"), 18);
        readonly Border filled = new Border { Height = 8, CornerRadius = new CornerRadius(4), HorizontalAlignment = HorizontalAlignment.Left };
        readonly Border rail = new Border { Width = SearchBar, Height = 8, CornerRadius = new CornerRadius(4), Margin = new Thickness(0, 16, 0, 30), HorizontalAlignment = HorizontalAlignment.Center, Opacity = 0 };
        readonly DateTime opened = DateTime.UtcNow;
        readonly Mascot hero = new Mascot(250, Level.Searching) { Cursor = Cursors.Hand };
        static int period;
        static bool bySession = true;

        Ledger ledger;
        Level level, viewed;
        DateTime day;
        string clip = Level.Searching;
        int counting, percent;
        bool sharing, making, listing;
        double scrolled;
        string said = "";
        TextBlock notice;

        public ConsumptionWindow(Bookkeeper books)
        {
            this.books = books;
            Ui.Dialog(this);
            Title = Say.It("Tes tokens");
            Resources = ScrollStyle.Load();
            Width = Wide + 40;
            Height = Tall + 40;
            Ui.Font(this);
            FontFamily = Look.TextFont;
            refresh.Tick += (s, e) => Count();
            refresh.Start();
            animation.Tick += hero.Tick;
            Ui.OnPress(hero, () => { if (level != null) View(Level.All[viewed == Level.All[0] ? level.Rank - 1 : viewed.Rank - 2]); });
            Settings.Changed += Restyle;
            Closed += (s, e) =>
            {
                Settings.Changed -= Restyle;
                refresh.Stop();
                animation.Running = false;
                ThreadPool.QueueUserWorkItem(_ => books.Rest());
            };
            Ui.OnEscape(this, Close);
            Pose(clip);
            Build();
            Count();
        }

        void Count()
        {
            if (Interlocked.Exchange(ref counting, 1) == 1) return;
            ThreadPool.QueueUserWorkItem(_ =>
            {
                Ledger fresh = null;
                try { fresh = books.Count(DateTime.Now.Date, Progress); }
                catch (System.IO.IOException) { }
                catch (UnauthorizedAccessException) { }
                catch (InvalidOperationException) { }
                finally { Interlocked.Exchange(ref counting, 0); }
                // Le comptage prend souvent un instant : on laisse à Klaybou le temps de chercher.
                var early = ShortestSearch - (DateTime.UtcNow - opened);
                if (early > TimeSpan.Zero) Thread.Sleep(early);
                if (fresh != null) Dispatcher.BeginInvoke(new Action(() => Show(fresh)));
            });
        }

        void Progress(double done)
        {
            var now = (int)(done * 100);
            if (ledger != null || Interlocked.Exchange(ref percent, now) == now) return;
            Dispatcher.BeginInvoke(new Action(() => { waiting.Text = Waiting(now); filled.Width = SearchBar * now / 100; rail.Opacity = 1; }));
        }

        static string Waiting(int percent) { return string.Format(Say.It("Je lis tes sessions… {0} %"), percent); }

        public void Show(Ledger fresh)
        {
            var today = DateTime.Now.Date;
            if (ledger != null && ledger.Total.All == fresh.Total.All && day == today) return;
            ledger = fresh;
            day = today;
            Build();
        }

        void Restyle()
        {
            Resources = ScrollStyle.Load();
            Pose(clip);
            Build();
        }

        void Pose(string next)
        {
            clip = next;
            hero.Play(clip);
            animation.Interval = 1.0 / hero.Rate;
            animation.Running = true;
        }

        void Build()
        {
            var reached = ledger == null ? null : Level.Of(ledger.Total.All);
            if (reached != level) Pose((level = viewed = reached).Clip);

            var page = new StackPanel { Margin = new Thickness(28, 20, 28, 0) };
            var top = new DockPanel { Margin = new Thickness(0, 0, -12, 0) };
            var close = Look.RoundIcon("\uE8BB", Say.It("Fermer"), Close);
            DockPanel.SetDock(close, Dock.Right);
            top.Children.Add(close);
            if (ledger != null && ledger.Total.All > 0)
            {
                var share = Look.Chip(Say.It(sharing || listing ? "Retour" : "Partager"), false, () => { sharing = !sharing && !listing; listing = false; said = ""; Build(); });
                share.Margin = new Thickness(0, 0, 10, 0);
                DockPanel.SetDock(share, Dock.Right);
                top.Children.Add(share);
            }
            var title = Look.Label(Say.It(sharing ? "Partager mes tokens" : listing ? (bySession ? "Toutes les sessions" : "Tous les modèles") : "Tes tokens"), 15, Look.Text);
            title.FontWeight = FontWeights.SemiBold;
            top.Children.Add(title);
            page.Children.Add(top);

            if (ledger == null)
            {
                Wrap(BuildSearch(top));
                return;
            }
            if (ledger.Total.All == 0) page.Children.Add(Note(Say.It("Aucun token compté pour l'instant."), 18));
            else if (sharing) FillShare(page);
            else if (listing) FillList(page);
            else Fill(page);

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(Side) });
            grid.ColumnDefinitions.Add(new ColumnDefinition());
            grid.Children.Add(BuildHero());
            Grid.SetColumn(page, 1);
            grid.Children.Add(page);

            Wrap(grid);
        }

        void Wrap(UIElement inside)
        {
            var frame = new Border { Width = Wide, Height = Tall, CornerRadius = new CornerRadius(22), Background = Look.Surface, BorderBrush = Look.Rim.Brush, BorderThickness = new Thickness(1), Child = inside };
            Ui.Shadow(frame);
            Ui.MoveBy(this, frame);
            Content = frame;
        }

        UIElement BuildSearch(DockPanel top)
        {
            Look.Detach(top);
            Look.Detach(hero);
            Look.Detach(waiting);
            if (rail.Child == null) rail.Child = filled;
            top.Margin = new Thickness(28, 20, 16, 0);
            waiting.Foreground = Look.Soft;
            waiting.FontSize = 15;
            waiting.HorizontalAlignment = HorizontalAlignment.Center;
            filled.Background = Look.Clay;
            var middle = new StackPanel { HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center };
            hero.Width = hero.Height = 330;
            middle.Children.Add(hero);
            middle.Children.Add(waiting);
            rail.Background = Look.Glass;
            Look.Detach(rail);
            middle.Children.Add(rail);
            var all = new Grid();
            all.Children.Add(middle);
            top.VerticalAlignment = VerticalAlignment.Top;
            all.Children.Add(top);
            return all;
        }

        UIElement BuildHero()
        {
            Look.Detach(hero);
            hero.Width = hero.Height = 250;
            var stack = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            stack.Children.Add(hero);
            if (level != null)
            {
                var total = ledger.Total.All;
                stack.Children.Add(Centered(string.Format(Say.It("Niveau {0} sur {1}"), viewed.Rank, Level.All.Length), 12.5, Look.Muted, 6));
                var name = Centered(Say.It(viewed.Name), 21, Look.Text, 1);
                name.FontFamily = Look.TitleFont;
                name.FontWeight = FontWeights.SemiBold;
                stack.Children.Add(name);
                stack.Children.Add(Centered(viewed == level ? string.Format(Say.It("{0} tokens au total"), Usage.Fine(total)) : string.Format(Say.It("Débloqué à {0}"), Usage.Short(viewed.From)), 13, Look.Soft, 2));

                const double bar = 190;
                var next = level.Next;
                var done = next == null ? 1 : (double)(total - level.From) / (next.From - level.From);
                stack.Children.Add(new Border { Width = bar, Height = 8, CornerRadius = new CornerRadius(4), Background = Look.Glass, Margin = new Thickness(0, 18, 0, 0), HorizontalAlignment = HorizontalAlignment.Center, Child = new Border { Width = Math.Max(8, bar * done), CornerRadius = new CornerRadius(4), Background = Look.ClayFill, HorizontalAlignment = HorizontalAlignment.Left } });
                stack.Children.Add(Centered(next == null ? Say.It("Niveau maximum") : string.Format(Say.It("{0} à {1}"), Say.It(next.Name), Usage.Short(next.From)), 12.5, Look.Muted, 7));
                if (level.Rank > 1) stack.Children.Add(BuildLadder());
                Ui.Tip(hero, Say.It("Clique pour changer de style"));
            }
            return new Border { Background = Look.Raised, CornerRadius = new CornerRadius(21, 0, 0, 21), Child = stack };
        }

        UIElement BuildLadder()
        {
            var ladder = new WrapPanel { Width = 210, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 16, 0, 0) };
            foreach (var l in Level.All.Take(level.Rank))
            {
                var step = l;
                var number = Look.Label(step.Rank.ToString(), 11.5, step == viewed ? Look.Ink : Look.Text);
                number.HorizontalAlignment = HorizontalAlignment.Center;
                var dot = new Border { Width = 24, Height = 24, CornerRadius = new CornerRadius(12), Margin = new Thickness(3), Child = number };
                Ui.Tip(dot, Say.It(step.Name));
                if (step == viewed) dot.Background = Look.ClayFill;
                else Look.Interactive(dot, Look.GlassHover, Look.Muted, () => View(step));
                ladder.Children.Add(dot);
            }
            return ladder;
        }

        void View(Level step)
        {
            viewed = step;
            Pose(step.Clip);
            Build();
        }

        static TextBlock Centered(string text, double size, Brush color, double above)
        {
            var label = Look.Label(text, size, color);
            label.HorizontalAlignment = HorizontalAlignment.Center;
            label.Margin = new Thickness(12, above, 12, 0);
            return label;
        }

        void Fill(Panel page)
        {
            var shown = ledger.Of(period);
            var today = Figure(Say.It("Aujourd'hui"), ledger.Today.All, Prices.Shown ? Prices.Text(ledger.Today.Cost) : string.Format(Say.It("dont {0} hors cache"), Usage.Short(ledger.Today.Fresh)));
            today.VerticalAlignment = VerticalAlignment.Bottom;
            DockPanel.SetDock(today, Dock.Right);
            var total = new StackPanel();
            total.Children.Add(new TextBlock { Text = Usage.Fine(shown.Total.All), FontFamily = Look.TitleFont, FontSize = 46, FontWeight = FontWeights.SemiBold, Foreground = Look.Text });
            total.Children.Add(Look.Label(string.Format(Say.It("tokens depuis le {0}"), Day(period == 0 ? ledger.Since : day.AddDays(1 - period), true)), 14, Look.Soft));
            if (Prices.Shown)
            {
                var cost = Look.Label(string.Format(Say.It("{0} au prix de l'API"), Prices.Text(shown.Total.Cost)), 13, Look.Clay);
                cost.Margin = new Thickness(0, 2, 0, 0);
                Ui.Tip(cost, Say.It("Ce que tes tokens coûteraient au prix public de l'API Claude. Avec un abonnement, ce n'est pas ce que tu paies.") + (Prices.Currency == "EUR" ? "\n" + string.Format(Say.It("Taux utilisé : 1 $ = {0} €"), Prices.Rate) : ""));
                total.Children.Add(cost);
            }
            var head = new DockPanel { Margin = new Thickness(0, 6, 0, 0) };
            head.Children.Add(today);
            head.Children.Add(total);
            page.Children.Add(head);

            page.Children.Add(Periods());
            page.Children.Add(Trio(14,
                Figure(Say.It("Écrits par Claude"), shown.Total.Written, null),
                Figure(Say.It("Lus par Claude"), shown.Total.Read, null),
                Figure(Say.It("Relus depuis le cache"), shown.Total.Cached, null)));

            AddDays(page);
            AddShares(page, shown);
            page.Children.Add(Note(Say.It(bySession && period == 0 && ledger.Forgotten ? "Les sessions effacées ne sont pas dans ce classement." : "Sessions de cet ordinateur, cache compris."), 10));
        }

        UIElement Periods() { return Trio(14, Tab(7, "7 jours"), Tab(30, "30 jours"), Tab(0, "Depuis le début")); }

        void FillShare(Panel page)
        {
            var picture = Share.Draw(ledger, period, level, day);
            page.Children.Add(Periods());
            var preview = new Image { Source = picture, Width = Inner, Height = Inner * Share.Tall / Share.Wide, Margin = new Thickness(0, 16, 0, 0), Clip = Ui.Rounded(new Rect(0, 0, Inner, Inner * Share.Tall / Share.Wide), 14) };
            Ui.Smooth(preview);
            page.Children.Add(preview);

            var row = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 16, 0, 0) };
            row.Children.Add(Look.Button(null, Say.It("Copier l'image"), Look.Ink, Look.ClayFill, Look.ClayHover, () => Tell(Ui.Copy(picture) ? Say.It("Copiée. Colle-la où tu veux.") : Say.It("La copie n'a pas marché. Réessaie."))));
            row.Children.Add(Look.Button(null, Say.It("Enregistrer"), Look.Text, Look.Glass, Look.GlassHover, () => Tell(Share.Save(picture) ? Say.It("Enregistrée dans tes images.") : Say.It("L'enregistrement n'a pas marché. Réessaie."))));
            row.Children.Add(Look.Button(null, Say.It("GIF animé"), Look.Text, Look.Glass, Look.GlassHover, MakeGif));
            page.Children.Add(row);
            notice = Look.Label(said, 13, Look.Text);
            notice.Margin = new Thickness(0, 12, 0, 0);
            page.Children.Add(notice);
            page.Children.Add(Note(Say.It("Le nom de tes sessions n'apparaît pas dessus."), 4));
        }

        void MakeGif()
        {
            if (making) return;
            making = true;
            Tell(Say.It("Je prépare le GIF…"));
            Share.Animate(ledger, period, level, day, Dispatcher, file =>
            {
                making = false;
                Tell(Say.It(file == null ? "L'enregistrement n'a pas marché. Réessaie." : Ui.CopyFile(file) ? "GIF copié et enregistré dans tes images. Colle-le où tu veux." : "Enregistrée dans tes images."));
            });
        }

        void Tell(string text) { notice.Text = said = text; }

        FrameworkElement Tab(int days, string name)
        {
            var chosen = period == days;
            var tab = new Border { Child = Figure(Say.It(name), ledger.Of(days).Total.All, null), CornerRadius = new CornerRadius(14), Padding = new Thickness(12, 9, 8, 10), BorderThickness = new Thickness(2), BorderBrush = chosen ? Look.Clay : Brushes.Transparent };
            Look.Interactive(tab, Look.Glass, chosen ? Look.Glass : Look.GlassHover, () => { period = days; said = ""; scrolled = 0; Build(); });
            return tab;
        }

        static TextBlock Note(string text, double above)
        {
            var note = Look.Label(text, 12.5, Look.Muted);
            note.Margin = new Thickness(0, above, 0, 0);
            return note;
        }

        public static FrameworkElement Figure(string name, long tokens, string detail)
        {
            var stack = new StackPanel();
            stack.Children.Add(Look.Label(name, 12.5, Look.Muted));
            var value = Look.Label(Usage.Fine(tokens), 19, Look.Text);
            value.FontWeight = FontWeights.SemiBold;
            value.Margin = new Thickness(0, 2, 0, 0);
            stack.Children.Add(value);
            if (detail != null) stack.Children.Add(Look.Label(detail, 12, Look.Muted));
            return stack;
        }

        static UIElement Trio(double above, params FrameworkElement[] cells)
        {
            var grid = new Grid { Margin = new Thickness(-5, above, -5, 0) };
            for (var i = 0; i < cells.Length; i++)
            {
                grid.ColumnDefinitions.Add(new ColumnDefinition());
                cells[i].Margin = new Thickness(5, 0, 5, 0);
                Grid.SetColumn(cells[i], i);
                grid.Children.Add(cells[i]);
            }
            return grid;
        }

        static DockPanel Heading(string title, FrameworkElement side)
        {
            var row = new DockPanel { Margin = new Thickness(0, 20, 0, 8) };
            if (side != null)
            {
                DockPanel.SetDock(side, Dock.Right);
                row.Children.Add(side);
            }
            var label = Look.Label(title, 13.5, Look.Text);
            label.FontWeight = FontWeights.SemiBold;
            row.Children.Add(label);
            return row;
        }

        void AddDays(Panel page)
        {
            var bars = ledger.Chart(period, day);
            var starts = bars.Starts;
            var amounts = bars.Amounts;
            var byMonth = bars.ByMonth;

            Func<string, int, string> tell = (format, i) => string.Format(Say.It(format), byMonth ? MonthName(starts[i]) : Day(starts[i], false), Usage.Fine(amounts[i]));
            var highest = bars.Highest;
            var record = tell(byMonth ? "Record : {1} en {0}" : "Record : {1} le {0}", Array.IndexOf(amounts, highest));
            var readout = Look.Label(record, 12.5, Look.Muted);
            page.Children.Add(Heading(Say.It(byMonth ? "Par mois" : "Par jour"), readout));

            var chart = new Grid { Height = ChartHeight };
            for (var i = 0; i < starts.Length; i++)
            {
                var rank = i;
                chart.ColumnDefinitions.Add(new ColumnDefinition());
                var bar = new Border { Height = amounts[i] == 0 ? 0 : Math.Max(2, ChartHeight * amounts[i] / highest), MaxWidth = WidestBar, Margin = new Thickness(1, 0, 1, 0), CornerRadius = new CornerRadius(3, 3, 0, 0), Background = Look.Clay, VerticalAlignment = VerticalAlignment.Bottom };
                var slot = new Border { Background = Brushes.Transparent, Child = bar };
                Ui.OnHover(slot, () => { slot.Background = Look.Glass; readout.Text = tell("{0} : {1}", rank); readout.Foreground = Look.Text; }, () => { slot.Background = Brushes.Transparent; readout.Text = record; readout.Foreground = Look.Muted; });
                Grid.SetColumn(slot, i);
                chart.Children.Add(slot);
            }
            page.Children.Add(chart);
            page.Children.Add(new Border { Height = 1, Background = Look.Line });

            var ends = new DockPanel { Margin = new Thickness(0, 4, 0, 0) };
            var end = Look.Label(byMonth ? MonthName(starts.Last()) : Say.It("Aujourd'hui"), 12, Look.Muted);
            DockPanel.SetDock(end, Dock.Right);
            ends.Children.Add(end);
            ends.Children.Add(Look.Label(byMonth ? MonthName(starts[0]) : Day(starts[0], false), 12, Look.Muted));
            page.Children.Add(ends);
        }

        TextBlock Choice(string name, bool sessions)
        {
            var label = Look.Label(Say.It(name), 13.5, bySession == sessions ? Look.Text : Look.Muted);
            label.FontWeight = FontWeights.SemiBold;
            label.Margin = new Thickness(0, 0, 18, 0);
            if (bySession == sessions) return label;
            label.Cursor = Cursors.Hand;
            Ui.OnHover(label, () => label.Foreground = Look.Soft, () => label.Foreground = Look.Muted);
            Ui.OnPress(label, () => { bySession = sessions; scrolled = 0; Build(); });
            return label;
        }

        List<Part> Shares(Ledger shown)
        {
            if (bySession) return shown.Sessions.Select(s => new Part { Name = s.Key, Tokens = s.Value, Cost = shown.SessionCosts.ContainsKey(s.Key) ? shown.SessionCosts[s.Key] : 0 }).ToList();
            return shown.Models.Where(m => m.Value.All > 0).GroupBy(m => Ledger.Nickname(m.Key)).Select(g => new Part { Name = g.Key, Tokens = g.Sum(m => m.Value.All), Cost = g.Sum(m => m.Value.Cost) }).OrderByDescending(m => m.Tokens).ToList();
        }

        void AddShares(Panel page, Ledger shown)
        {
            var shares = Shares(shown);
            var tabs = new DockPanel { Margin = new Thickness(0, 14, 0, 7) };
            if (shares.Count > MostShares)
            {
                var more = Look.Label(string.Format(Say.It("Tout voir ({0})"), shares.Count), 12.5, Look.Clay);
                more.Cursor = Cursors.Hand;
                Ui.OnHover(more, () => more.Foreground = Look.Text, () => more.Foreground = Look.Clay);
                Ui.OnPress(more, () => { listing = true; Build(); });
                DockPanel.SetDock(more, Dock.Right);
                tabs.Children.Add(more);
            }
            tabs.Children.Add(Choices());
            page.Children.Add(tabs);
            if (shares.Count == 0) return;

            var named = shares.Count > MostShares ? MostShares - 1 : shares.Count;
            var others = shares.Skip(named).ToList();
            foreach (var share in shares.Take(named)) page.Children.Add(BuildShare(share, shares[0].Tokens, false));
            if (others.Count > 0) page.Children.Add(BuildShare(new Part { Name = string.Format(Say.It("{0} autres"), others.Count), Tokens = others.Sum(s => s.Tokens), Cost = others.Sum(s => s.Cost) }, 0, false));
        }

        // Toutes les sessions ou tous les modèles, avec le prix de chacun.
        void FillList(Panel page)
        {
            var shares = Shares(ledger.Of(period));
            page.Children.Add(Periods());
            var tabs = Choices();
            tabs.Margin = new Thickness(0, 16, 0, 9);
            page.Children.Add(tabs);
            var rows = new StackPanel { Margin = new Thickness(0, 0, 10, 0) };
            foreach (var share in shares) rows.Children.Add(BuildShare(share, shares[0].Tokens, true));
            var list = new ScrollViewer { Height = ListHeight, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, Content = rows, Margin = new Thickness(0, 0, -10, 0) };
            Ui.KeepScroll(list, scrolled, at => scrolled = at);
            page.Children.Add(list);
            page.Children.Add(Note(Say.It(bySession && period == 0 && ledger.Forgotten ? "Les sessions effacées ne sont pas dans ce classement." : "Sessions de cet ordinateur, cache compris."), 10));
        }

        StackPanel Choices()
        {
            var choices = new StackPanel { Orientation = Orientation.Horizontal };
            choices.Children.Add(Choice("Par session", true));
            choices.Children.Add(Choice("Par modèle", false));
            return choices;
        }

        UIElement BuildShare(Part share, long highest, bool priced)
        {
            const double value = 74, price = 78;
            priced = priced && Prices.Shown;
            var name = bySession ? 230.0 : priced ? 130.0 : 100.0;
            var row = new DockPanel { Margin = new Thickness(0, 0, 0, priced || listing ? 8 : 5) };
            var label = Look.Label(share.Name, 13, Look.Soft);
            label.Width = name - 10;
            label.Margin = new Thickness(0, 0, 10, 0);
            if (bySession) Ui.Tip(label, share.Name);
            row.Children.Add(label);
            if (priced)
            {
                var cost = Look.Label(Prices.Text(share.Cost), 12.5, Look.Muted);
                cost.Width = price;
                cost.TextAlignment = TextAlignment.Right;
                DockPanel.SetDock(cost, Dock.Right);
                row.Children.Add(cost);
            }
            var amount = Look.Label(Usage.Fine(share.Tokens), 13, Look.Text);
            amount.Width = value;
            amount.TextAlignment = TextAlignment.Right;
            DockPanel.SetDock(amount, Dock.Right);
            if (!priced && Prices.Shown) Ui.Tip(amount, Prices.Text(share.Cost));
            row.Children.Add(amount);
            row.Children.Add(new Border { Height = 10, Width = highest == 0 ? 0 : Math.Max(3, (Inner - name - value - (priced ? price : 0)) * share.Tokens / highest), CornerRadius = new CornerRadius(0, 4, 4, 0), Background = Look.Clay, HorizontalAlignment = HorizontalAlignment.Left, VerticalAlignment = VerticalAlignment.Center });
            return row;
        }

        static string MonthName(DateTime month)
        {
            var format = Say.Language == "ja" || Say.Language == "zh" ? "yyyy年M月" : Say.Language == "ko" ? "yyyy년 M월" : Say.Language == "es" || Say.Language == "pt" ? "MMMM 'de' yyyy" : "MMMM yyyy";
            return month.ToString(format, Say.Culture);
        }

        static readonly Dictionary<string, string> DayFormats = new Dictionary<string, string>
        {
            { "fr", "d MMMM" }, { "en", "MMMM d" }, { "de", "d. MMMM" }, { "es", "d 'de' MMMM" }, { "it", "d MMMM" }, { "pt", "d 'de' MMMM" }, { "id", "d MMMM" }, { "hi", "d MMMM" }, { "ja", "M月d日" }, { "ko", "M월 d일" }, { "zh", "M月d日" }
        };

        public static string Day(DateTime day, bool year)
        {
            var format = DayFormats[Say.Language];
            if (year) format = Say.Language == "en" ? format + ", yyyy" : Say.Language == "es" || Say.Language == "pt" ? format + " 'de' yyyy" : Say.Language == "ja" || Say.Language == "zh" ? "yyyy年" + format : Say.Language == "ko" ? "yyyy년 " + format : format + " yyyy";
            var text = day.ToString(format, Say.Culture);
            return Say.French && day.Day == 1 ? "1er" + text.Substring(1) : text;
        }
    }
}
