using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace Klaybou
{
    public static class Look
    {
        public static readonly FontFamily TextFont = new FontFamily("Segoe UI Variable Text, Segoe UI, SF Pro Text, Helvetica Neue, Inter, Cantarell, Ubuntu, Noto Sans");
        public static readonly FontFamily TitleFont = new FontFamily("Segoe UI Variable Display, Segoe UI, SF Pro Display, Helvetica Neue, Inter, Cantarell, Ubuntu, Noto Sans");

        class Shade
        {
            readonly Brush dark, white;

            public Shade(uint dark, uint white) { this.dark = Solid(Argb(dark)); this.white = Solid(Argb(white)); }

            public Brush Brush { get { return Settings.White ? white : dark; } }
        }

        static readonly Shade
            text = new Shade(0xFFFAF9F5, 0xFF1D1B19), soft = new Shade(0xFFD3CFC6, 0xFF4B4741), muted = new Shade(0xFFA8A49B, 0xFF746F66),
            clay = new Shade(0xFFE38666, 0xFFC9603C), blue = new Shade(0xFF8AB8E8, 0xFF2A6FB8), green = new Shade(0xFF8CCB95, 0xFF2E8A46),
            glass = new Shade(0x1AFFFFFF, 0x12000000), glassHover = new Shade(0x2EFFFFFF, 0x22000000), rowHover = new Shade(0x14FFFFFF, 0x0D000000), line = new Shade(0x17FFFFFF, 0x17000000),
            well = new Shade(0x66000000, 0x0D000000), added = new Shade(0x383FB950, 0x3334A853), removed = new Shade(0x40F85149, 0x2EE5484D), lost = new Shade(0xFFF2928C, 0xFFC03A33), surface = new Shade(0xFF1B1918, 0xFFFBFAF7), raised = new Shade(0xFF262321, 0xFFF1EEE7);

        static readonly Brush darkPanel = Slope(0xFF141312, 0xFF24211F), whitePanel = Slope(0xFFFFFFFF, 0xFFF4F1EA);
        static readonly Pen darkRim = Edging(0x24FFFFFF), whiteRim = Edging(0x24000000);

        public static readonly Color ClayColor = Color.FromRgb(0xE3, 0x86, 0x66), BlueColor = Color.FromRgb(0x8A, 0xB8, 0xE8), GreenColor = Color.FromRgb(0x8C, 0xCB, 0x95);

        public static readonly Brush Ink = Solid(0xFF, 0x1A, 0x18, 0x17), Snow = Solid(0xFF, 0xFF, 0xFF, 0xFF);
        public static readonly Brush ClayFill = Solid(ClayColor), ClayHover = Solid(0xFF, 0xF0, 0x9C, 0x7E);
        public static readonly Brush Red = Solid(0xFF, 0xCF, 0x3E, 0x36), RedHover = Solid(0xFF, 0xDD, 0x51, 0x48);

        public static Brush Text { get { return text.Brush; } }
        public static Brush Soft { get { return soft.Brush; } }
        public static Brush Muted { get { return muted.Brush; } }
        public static Brush Clay { get { return clay.Brush; } }
        public static Brush Blue { get { return blue.Brush; } }
        public static Brush Green { get { return green.Brush; } }
        public static Brush Glass { get { return glass.Brush; } }
        public static Brush GlassHover { get { return glassHover.Brush; } }
        public static Brush RowHover { get { return rowHover.Brush; } }
        public static Brush Line { get { return line.Brush; } }
        public static Brush Well { get { return well.Brush; } }
        public static Brush Added { get { return added.Brush; } }
        public static Brush Removed { get { return removed.Brush; } }
        public static Brush Lost { get { return lost.Brush; } }
        public static Brush Surface { get { return surface.Brush; } }
        public static Brush Raised { get { return raised.Brush; } }
        public static Brush Panel { get { return Settings.White ? whitePanel : darkPanel; } }
        public static Pen Rim { get { return Settings.White ? whiteRim : darkRim; } }

        static Color Argb(uint c) { return Color.FromArgb((byte)(c >> 24), (byte)(c >> 16), (byte)(c >> 8), (byte)c); }

        static Brush Slope(uint from, uint to) { return Ui.Gradient(new Point(0, 0), new Point(0, 1), false, new GradientStop(Argb(from), 0), new GradientStop(Argb(to), 1)); }

        static Pen Edging(uint color) { return Ui.Pen(Solid(Argb(color)), 1, false); }

        public static Brush Solid(byte a, byte r, byte g, byte b) { return Solid(Color.FromArgb(a, r, g, b)); }

        public static Brush Solid(Color c) { return Ui.Brush(c); }

        public static TextBlock Label(string text, double size, Brush color)
        {
            return new TextBlock { Text = text, FontSize = size, Foreground = color, TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center };
        }

        public static Glyph Icon(string glyph, double size, Brush color)
        {
            return new Glyph(glyph, size) { Foreground = color, VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Center };
        }

        public static Border Button(string glyph, string text, Brush ink, Brush normal, Brush hover, Action action, string key = "")
        {
            var row = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            if (glyph != null)
            {
                var icon = Icon(glyph, 14, ink);
                icon.Margin = new Thickness(0, 1, 8, 0);
                row.Children.Add(icon);
            }
            var label = Label(text, 13.5, ink);
            label.FontWeight = FontWeights.SemiBold;
            row.Children.Add(label);
            if (key != "")
            {
                var cap = Label(key, 11.5, ink);
                cap.FontWeight = FontWeights.SemiBold;
                row.Children.Add(new Border { BorderBrush = ink, BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(5), Padding = new Thickness(5, 0, 5, 1), Margin = new Thickness(9, 1, -5, 0), VerticalAlignment = VerticalAlignment.Center, Opacity = 0.75, Child = cap });
            }
            var b = new Border { Height = 34, CornerRadius = new CornerRadius(17), Padding = new Thickness(16, 0, 17, 1), Margin = new Thickness(0, 0, 8, 0), Child = row };
            Interactive(b, normal, hover, action);
            return b;
        }

        public static Border RoundIcon(string glyph, string tip, Action action)
        {
            var b = new Border { Width = 28, Height = 28, CornerRadius = new CornerRadius(14), Child = Icon(glyph, 10, Muted) };
            Ui.Tip(b, tip);
            Interactive(b, Brushes.Transparent, Glass, action);
            return b;
        }

        public static Border RowButton(string glyph, string tip, Action action)
        {
            var icon = Icon(glyph, 14, Clay);
            var b = new Border { Width = 32, Height = 32, CornerRadius = new CornerRadius(16), Margin = new Thickness(8, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center, Child = icon };
            var idle = Clay;
            Interactive(b, Glass, ClayFill, action);
            Ui.Tip(b, tip);
            Ui.OnHover(b, () => icon.Foreground = Ink, () => icon.Foreground = idle);
            return b;
        }

        public static Border HeaderButton(string glyph, string tip, double left, Action action)
        {
            var icon = Icon(glyph, 12, Soft);
            var b = new Border { Width = 24, Height = 24, CornerRadius = new CornerRadius(12), Margin = new Thickness(left, 0, 0, 0), HorizontalAlignment = HorizontalAlignment.Left, VerticalAlignment = VerticalAlignment.Center, Child = icon };
            Ui.Tip(b, tip);
            Interactive(b, Glass, GlassHover, action);
            return b;
        }

        public static Border Swatch(Brush color, string tip, bool chosen, Action action)
        {
            var dot = new Border { Width = 22, Height = 22, CornerRadius = new CornerRadius(11), Background = color };
            var b = new Border { Width = 32, Height = 32, CornerRadius = new CornerRadius(16), BorderThickness = new Thickness(2), BorderBrush = chosen ? Text : Brushes.Transparent, Margin = new Thickness(0, 0, 2, 2), Child = dot };
            Ui.Tip(b, tip);
            Interactive(b, Brushes.Transparent, Glass, action);
            return b;
        }

        public static Border Tile(ImageSource picture, string tip, bool chosen, Action action)
        {
            var image = new Image { Source = picture, Width = 74, Height = 74, Margin = new Thickness(-6, -10, -6, -8) };
            Ui.Smooth(image);
            var b = new Border { Width = 74, Height = 62, CornerRadius = new CornerRadius(12), BorderThickness = new Thickness(2), BorderBrush = chosen ? ClayFill : Brushes.Transparent, Margin = new Thickness(0, 0, 6, 6), Child = image };
            Ui.Tip(b, tip);
            Interactive(b, Glass, GlassHover, action);
            return b;
        }

        public static Border Chip(string text, bool chosen, Action action)
        {
            var label = Label(text, 13, chosen ? Surface : Text);
            var b = new Border { Height = 30, CornerRadius = new CornerRadius(15), Padding = new Thickness(13, 0, 13, 1), Margin = new Thickness(0, 0, 6, 6), Child = label };
            Interactive(b, chosen ? Text : Glass, chosen ? Text : GlassHover, action);
            return b;
        }

        public static void Detach(FrameworkElement element)
        {
            if (element.Parent is Panel) ((Panel)element.Parent).Children.Remove(element);
            else if (element.Parent is Border) ((Border)element.Parent).Child = null;
        }

        public static void Interactive(Border b, Brush normal, Brush hover, Action action)
        {
            b.Background = normal;
            b.Cursor = Cursors.Hand;
            Ui.OnHover(b, () => b.Background = hover, () => b.Background = normal);
            Ui.OnPress(b, action);
        }
    }

    public class Spring
    {
        public double Value, Target;
        double speed;

        public Spring(double value) { Value = Target = value; }

        public bool Resting { get { return Math.Abs(Value - Target) < 0.2 && Math.Abs(speed) < 2; } }

        public void Settle()
        {
            Value = Target;
            speed = 0;
        }

        public void Tick(double seconds)
        {
            const double stiffness = 300, damping = 27;
            for (var left = seconds; left > 0; left -= 0.004)
            {
                var step = Math.Min(left, 0.004);
                speed += ((Target - Value) * stiffness - speed * damping) * step;
                Value += speed * step;
            }
            if (Resting) { Value = Target; speed = 0; }
        }
    }

    public class StateMark : Drawn
    {
        readonly Pen Track = Round(Look.Solid(Color.FromArgb(0x40, Look.BlueColor.R, Look.BlueColor.G, Look.BlueColor.B)), 2);
        readonly Pen Arc = Round(Look.Blue, 2);
        readonly Pen Check = Round(Settings.White ? Look.Snow : Look.Ink, 1.6);

        readonly State state;
        double time;

        public StateMark(State state, Thickness margin)
        {
            this.state = state;
            Width = Height = 14;
            Margin = margin;
            VerticalAlignment = VerticalAlignment.Center;
        }

        public void Tick(double seconds)
        {
            if (state != State.Working && state != State.Waiting) return;
            time += seconds;
            InvalidateVisual();
        }

        protected override void OnRender(DrawingContext dc)
        {
            var center = new Point(7, 7);
            if (state == State.Working)
            {
                dc.DrawEllipse(null, Track, center, 5.5, 5.5);
                var a = time * 5;
                var from = new Point(7 + 5.5 * Math.Cos(a), 7 + 5.5 * Math.Sin(a));
                var to = new Point(7 + 5.5 * Math.Cos(a + 1.9), 7 + 5.5 * Math.Sin(a + 1.9));
                var g = new StreamGeometry();
                using (var c = g.Open())
                {
                    c.BeginFigure(from, false, false);
                    c.ArcTo(to, new Size(5.5, 5.5), 0, false, SweepDirection.Clockwise, true, true);
                    c.Finish(false);
                }
                dc.DrawGeometry(null, Arc, g);
            }
            else if (state == State.Waiting)
            {
                var pulse = time * 0.8 % 1;
                dc.DrawEllipse(Look.Solid(Color.FromArgb((byte)(90 * (1 - pulse)), Look.ClayColor.R, Look.ClayColor.G, Look.ClayColor.B)), null, center, 4 + 5 * pulse, 4 + 5 * pulse);
                dc.DrawEllipse(Look.Clay, null, center, 4.5, 4.5);
            }
            else if (state == State.Done)
            {
                dc.DrawEllipse(Look.Green, null, center, 7, 7);
                dc.DrawLine(Check, new Point(4.2, 7.3), new Point(6.2, 9.3));
                dc.DrawLine(Check, new Point(6.2, 9.3), new Point(9.9, 5.1));
            }
            else dc.DrawEllipse(Look.Muted, null, center, 3, 3);
        }

        static Pen Round(Brush brush, double thickness) { return Ui.Pen(brush, thickness, true); }
    }

    public class VoiceWave : Drawn
    {
        const int Bars = 25;
        const double Step = 6;

        readonly double[] levels = new double[Bars];
        readonly bool[] byClaude = new bool[Bars];
        double current, clock, time, room;

        public double Level;
        public bool Claude;

        public VoiceWave()
        {
            Height = 30;
            HorizontalAlignment = HorizontalAlignment.Left;
        }

        protected override Size MeasureOverride(Size available)
        {
            room = Math.Min(available.Width, Bars * Step);
            return new Size(room, Height);
        }

        public void Tick(double seconds)
        {
            time += seconds;
            clock += seconds;
            current += (Level - current) * Math.Min(1, seconds * 14);
            while (clock > 0.05)
            {
                clock -= 0.05;
                Array.Copy(levels, 1, levels, 0, Bars - 1);
                Array.Copy(byClaude, 1, byClaude, 0, Bars - 1);
                levels[Bars - 1] = current * (0.62 + 0.38 * Math.Sin(time * 23));
                byClaude[Bars - 1] = Claude;
            }
            InvalidateVisual();
        }

        protected override void OnRender(DrawingContext dc)
        {
            // Les barres les plus récentes sont à droite : ce sont elles qu'on garde si la place manque.
            var hidden = Math.Max(0, Bars - (int)(room / Step));
            for (var i = hidden; i < Bars; i++)
            {
                var h = 3 + (Height - 3) * Math.Min(1, Math.Max(0, levels[i]));
                var bar = new Rect((i - hidden) * Step, (Height - h) / 2, 3, h);
                var ink = byClaude[i] ? Look.Clay : Look.Text;
                Ui.Faded(dc, 0.35 + 0.65 * i / (Bars - 1), () => dc.DrawRoundedRectangle(ink, null, bar, 1.5, 1.5));
            }
        }
    }
}
