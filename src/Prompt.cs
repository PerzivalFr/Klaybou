using System;
using System.Windows;
using System.Windows.Controls;

namespace Klaybou
{
    public class Prompt : Window
    {
        readonly Mascot model;
        readonly Beat beat = new Beat();
        readonly StackPanel rows = new StackPanel();
        bool? answer;
        Launch launch = Launch.Windows;

        Prompt(string clip, double size)
        {
            Ui.Dialog(this);
            Ui.Font(this);
            FontFamily = Look.TextFont;
            Title = "Klaybou";
            SizeToContent = SizeToContent.WidthAndHeight;
            model = new Mascot(size, clip);
            beat.Tick += seconds => model.Tick(seconds);
            beat.Interval = 1.0 / Math.Max(2, model.Rate);
            beat.Running = true;
            Closed += (s, e) => beat.Running = false;
            Loaded += (s, e) => Activate();
            Ui.OnEscape(this, Close);
        }

        // Null si la fenêtre est fermée sans choisir.
        public static Launch? Install(out bool closed)
        {
            var prompt = Welcome();
            prompt.ShowDialog();
            closed = prompt.answer == null;
            return prompt.answer == true ? prompt.launch : (Launch?)null;
        }

        public static bool Ask(string question, string yes)
        {
            var prompt = Small(Say.It(question), "talk", yes, "Annuler");
            prompt.ShowDialog();
            return prompt.answer == true;
        }

        public static void Tell(string text) { Small(text, "work", "Fermer", null).ShowDialog(); }

        public static Prompt Welcome()
        {
            var prompt = new Prompt("wave", 220);
            var texts = new StackPanel { Margin = new Thickness(28, 24, 28, 0) };
            texts.Children.Add(Heading(Say.It("Installer Klaybou"), 24));
            var pitch = Look.Label(Say.It("Tes sessions Claude Code, sans quitter ton jeu."), 14, Look.Soft);
            pitch.TextWrapping = TextWrapping.Wrap;
            pitch.Margin = new Thickness(0, 4, 0, 18);
            texts.Children.Add(pitch);
            var when = Look.Label(Say.It("Quand le lancer ?"), 13.5, Look.Text);
            when.FontWeight = FontWeights.SemiBold;
            when.Margin = new Thickness(0, 0, 0, 8);
            texts.Children.Add(when);
            texts.Children.Add(prompt.rows);
            prompt.FillRows();

            var right = new DockPanel { Width = 450 };
            var bottom = prompt.Buttons("Installer", "Juste l'essayer");
            DockPanel.SetDock(bottom, Dock.Bottom);
            right.Children.Add(bottom);
            right.Children.Add(texts);
            var side = new Border { Width = 250, Background = Look.Raised, CornerRadius = new CornerRadius(21, 0, 0, 21), Child = prompt.model };
            prompt.model.VerticalAlignment = VerticalAlignment.Center;
            prompt.Frame(side, right, true);
            return prompt;
        }

        public static Prompt Small(string text, string clip, string yes, string no)
        {
            var prompt = new Prompt(clip, 120);
            var label = Heading(text, 16);
            label.TextWrapping = TextWrapping.Wrap;
            label.Margin = new Thickness(4, 30, 28, 0);
            var right = new DockPanel { Width = 350, MinHeight = 170 };
            var bottom = prompt.Buttons(yes, no);
            DockPanel.SetDock(bottom, Dock.Bottom);
            right.Children.Add(bottom);
            right.Children.Add(label);
            prompt.model.Margin = new Thickness(18, 0, 8, 0);
            prompt.model.VerticalAlignment = VerticalAlignment.Center;
            prompt.Frame(prompt.model, right, false);
            return prompt;
        }

        static TextBlock Heading(string text, double size)
        {
            var label = Look.Label(text, size, Look.Text);
            label.FontFamily = Look.TitleFont;
            label.FontWeight = FontWeights.SemiBold;
            return label;
        }

        void Frame(FrameworkElement left, FrameworkElement right, bool closable)
        {
            var line = new DockPanel();
            line.Children.Add(left);
            line.Children.Add(right);
            var all = new Grid();
            all.Children.Add(line);
            if (closable)
            {
                var close = Look.RoundIcon("\uE8BB", Say.It("Fermer"), Close);
                close.HorizontalAlignment = HorizontalAlignment.Right;
                close.VerticalAlignment = VerticalAlignment.Top;
                close.Margin = new Thickness(0, 14, 14, 0);
                all.Children.Add(close);
            }
            var frame = new Border { Margin = new Thickness(20), CornerRadius = new CornerRadius(22), Background = Look.Surface, BorderBrush = Look.Rim.Brush, BorderThickness = new Thickness(1), Child = all };
            Ui.Shadow(frame);
            Ui.MoveBy(this, left);
            Content = frame;
        }

        FrameworkElement Buttons(string yes, string no)
        {
            var bottom = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(28, 18, 28, 24) };
            if (no != null) bottom.Children.Add(Look.Button(null, Say.It(no), Look.Text, Look.Glass, Look.GlassHover, () => Reply(false)));
            var main = Look.Button(null, Say.It(yes), Look.Ink, Look.ClayFill, Look.ClayHover, () => Reply(true));
            main.Margin = new Thickness(0);
            bottom.Children.Add(main);
            return bottom;
        }

        void Reply(bool value)
        {
            answer = value;
            Close();
        }

        void FillRows()
        {
            rows.Children.Clear();
            AddRow(Launch.Windows, "Quand j'allume mon ordinateur", "Il est là dès que ta session s'ouvre.");
            AddRow(Launch.Claude, "Quand j'ouvre Claude", "Il apparaît avec l'app Claude et disparaît quand tu la quittes.");
            AddRow(Launch.Never, "Seulement quand je l'ouvre", "Il ne se lance jamais tout seul.");
        }

        void AddRow(Launch when, string title, string detail)
        {
            var chosen = launch == when;
            var texts = new StackPanel();
            texts.Children.Add(Look.Label(Say.It(title), 14, Look.Text));
            var note = Look.Label(Say.It(detail), 12.5, Look.Muted);
            note.TextWrapping = TextWrapping.Wrap;
            texts.Children.Add(note);
            var dot = new Border { Width = 18, Height = 18, CornerRadius = new CornerRadius(9), BorderThickness = new Thickness(chosen ? 5.5 : 1.5), BorderBrush = chosen ? Look.Clay : Look.Muted, Margin = new Thickness(0, 0, 13, 0), VerticalAlignment = VerticalAlignment.Center };
            var line = new DockPanel();
            line.Children.Add(dot);
            line.Children.Add(texts);
            var row = new Border { Padding = new Thickness(14, 8, 14, 10), Margin = new Thickness(0, 0, 0, 6), CornerRadius = new CornerRadius(12), Child = line };
            Look.Interactive(row, Look.Glass, Look.GlassHover, () => { launch = when; FillRows(); });
            rows.Children.Add(row);
        }
    }
}
