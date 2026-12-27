using System;
using System.Collections.Generic;
using System.IO;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Threading;

namespace Klaybou
{
    public static class Share
    {
        public const double Wide = 640, Tall = 360;
        const double Side = 272, Hero = 256, ChartHeight = 58, WidestBar = 30, Sharpness = 2, GifSharpness = 1.25;
        const int MostTries = 600;

        public static string Folder = Path.Combine(Pictures, Settings.DefaultName);
        public static Action<string> Saved = Ui.Reveal;

        public static ImageSource Draw(Ledger ledger, int days, Level level, DateTime today) { return Ui.Snapshot(Card(ledger, days, level, today, new Image { Source = Sprites.Still(level.Clip) }), Wide, Tall, Sharpness); }

        static Grid Card(Ledger ledger, int days, Level level, DateTime today, Image hero)
        {
            var shown = ledger.Of(days);
            var trophy = new Grid();
            trophy.Children.Add(new Border { Width = Side, Height = Side, Background = Ui.Glow(Look.ClayColor, 90) });
            hero.Width = hero.Height = Hero;
            Ui.Smooth(hero);
            trophy.Children.Add(hero);
            var left = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            left.Children.Add(trophy);
            var name = Look.Label(Say.It(level.Name), 19, Look.Text);
            name.FontFamily = Look.TitleFont;
            name.FontWeight = FontWeights.SemiBold;
            name.HorizontalAlignment = HorizontalAlignment.Center;
            name.Margin = new Thickness(0, -8, 0, 0);
            left.Children.Add(name);
            var rank = Look.Label(string.Format(Say.It("Niveau {0} sur {1}"), level.Rank, Level.All.Length), 13, Look.Clay);
            rank.HorizontalAlignment = HorizontalAlignment.Center;
            left.Children.Add(rank);

            var right = new StackPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(14, 0, 34, 0) };
            var brand = Look.Label(Say.It("Mes tokens Claude Code"), 14, Look.Soft);
            brand.FontWeight = FontWeights.SemiBold;
            right.Children.Add(brand);
            right.Children.Add(new TextBlock { Text = Usage.Fine(shown.Total.All), FontFamily = Look.TitleFont, FontSize = 64, FontWeight = FontWeights.SemiBold, Foreground = Look.Text, Margin = new Thickness(-2, 0, 0, 0) });
            right.Children.Add(Look.Label(days == 0 ? string.Format(Say.It("tokens depuis le {0}"), ConsumptionWindow.Day(ledger.Since, true)) : string.Format(Say.It("tokens en {0} jours"), days), 15, Look.Soft));
            if (Prices.Shown)
            {
                var cost = Look.Label(string.Format(Say.It("{0} au prix de l'API"), Prices.Text(shown.Total.Cost)), 16, Look.Clay);
                cost.FontWeight = FontWeights.SemiBold;
                cost.Margin = new Thickness(0, 3, 0, 0);
                right.Children.Add(cost);
            }
            right.Children.Add(Chart(ledger.Chart(days, today)));

            var figures = new Grid { Margin = new Thickness(0, 14, 0, 0) };
            figures.ColumnDefinitions.Add(new ColumnDefinition());
            figures.ColumnDefinitions.Add(new ColumnDefinition());
            figures.Children.Add(ConsumptionWindow.Figure(Say.It("Écrits par Claude"), shown.Total.Written, null));
            var read = ConsumptionWindow.Figure(Say.It("Lus par Claude"), shown.Total.Read, null);
            Grid.SetColumn(read, 1);
            figures.Children.Add(read);
            right.Children.Add(figures);

            var card = new Grid { Width = Wide, Height = Tall, Background = Look.Panel };
            card.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(Side) });
            card.ColumnDefinitions.Add(new ColumnDefinition());
            card.Children.Add(left);
            Grid.SetColumn(right, 1);
            card.Children.Add(right);
            var signature = Look.Label(Settings.DefaultName, 12, Look.Muted);
            signature.HorizontalAlignment = HorizontalAlignment.Right;
            signature.VerticalAlignment = VerticalAlignment.Bottom;
            signature.Margin = new Thickness(0, 0, 16, 11);
            Grid.SetColumn(signature, 1);
            card.Children.Add(signature);
            Ui.Font(card);
            return card;
        }

        static UIElement Chart(Bars bars)
        {
            var highest = Math.Max(1, bars.Highest);
            var chart = new Grid { Height = ChartHeight, Margin = new Thickness(0, 16, 0, 0) };
            for (var i = 0; i < bars.Amounts.Length; i++)
            {
                chart.ColumnDefinitions.Add(new ColumnDefinition());
                var tokens = bars.Amounts[i];
                var bar = new Border { Height = tokens == 0 ? 0 : Math.Max(2, ChartHeight * tokens / highest), MaxWidth = WidestBar, Margin = new Thickness(1, 0, 1, 0), CornerRadius = new CornerRadius(3, 3, 0, 0), Background = Look.Clay, VerticalAlignment = VerticalAlignment.Bottom };
                Grid.SetColumn(bar, i);
                chart.Children.Add(bar);
            }
            return chart;
        }

        static string Pictures
        {
            get
            {
                var usual = Environment.GetFolderPath(Environment.SpecialFolder.MyPictures);
                return usual != "" ? usual : Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
            }
        }

        static string NewFile(string kind) { return Path.Combine(Folder, "klaybou-" + DateTime.Now.ToString("yyyy-MM-dd-HHmmss", System.Globalization.CultureInfo.InvariantCulture) + "." + kind); }

        // Une image par passage : dessiner les trente d'un coup figerait la fenêtre.
        public static void Animate(Ledger ledger, int days, Level level, DateTime today, Dispatcher dispatcher, Action<string> done)
        {
            var hero = new Image();
            var card = Card(ledger, days, level, today, hero);
            var frames = new List<byte[]>();
            var tries = 0;
            Action step = null;
            step = () =>
            {
                var sprites = Sprites.Ready(level.Clip);
                if (sprites == null && tries++ < MostTries)
                {
                    Later(dispatcher, step);
                    return;
                }
                if (sprites == null)
                {
                    done(null);
                    return;
                }
                var skip = sprites.Length > 2 ? 2 : 1;
                hero.Source = sprites[frames.Count * skip];
                frames.Add(Ui.Pixels(Ui.Snapshot(card, Wide, Tall, GifSharpness)));
                if (frames.Count * skip < sprites.Length)
                {
                    Later(dispatcher, step);
                    return;
                }
                ThreadPool.QueueUserWorkItem(_ =>
                {
                    var file = NewFile("gif");
                    try
                    {
                        Directory.CreateDirectory(Folder);
                        File.WriteAllBytes(file, Gif.Encode(frames, (int)(Wide * GifSharpness), (int)(Tall * GifSharpness), skip == 2 ? 7 : 50));
                    }
                    catch (IOException) { file = null; }
                    catch (UnauthorizedAccessException) { file = null; }
                    dispatcher.BeginInvoke(new Action(() => done(file)));
                });
            };
            step();
        }

        static void Later(Dispatcher dispatcher, Action step)
        {
            var timer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(15) };
            timer.Tick += (s, e) =>
            {
                timer.Stop();
                step();
            };
            timer.Start();
        }

        public static bool Save(ImageSource picture)
        {
            var file = NewFile("png");
            try
            {
                Directory.CreateDirectory(Folder);
                Ui.Save(picture, file);
            }
            catch (IOException) { return false; }
            catch (UnauthorizedAccessException) { return false; }
            Saved(file);
            return true;
        }
    }
}
