using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace Klaybou
{
    public class Slide : Canvas
    {
        const double Knob = 18;

        public event Action Moved = delegate { };
        public event Action Dropped = delegate { };

        readonly Border track = new Border { Height = 12, CornerRadius = new CornerRadius(6) };
        readonly Border knob = new Border { Width = Knob, Height = Knob, CornerRadius = new CornerRadius(Knob / 2), Background = Look.Snow, BorderBrush = Look.Solid(0x55, 0, 0, 0), BorderThickness = new Thickness(1) };
        double value;

        public Slide(Brush paint, double value, double width)
        {
            Width = width;
            Height = 26;
            Margin = new Thickness(0, 0, 14, 0);
            Background = Brushes.Transparent;
            Cursor = Cursors.Hand;
            track.Width = width;
            track.Background = paint;
            SetTop(track, 7);
            SetTop(knob, 4);
            Children.Add(track);
            Children.Add(knob);
            Value = value;
            Ui.OnDrag(this, Follow, Follow, () => Dropped());
        }

        public double Value
        {
            get { return value; }
            set
            {
                this.value = Math.Max(0, Math.Min(1, value));
                SetLeft(knob, this.value * (Width - Knob));
            }
        }

        public void Paint(Brush paint) { track.Background = paint; }

        void Follow(Point at)
        {
            Value = (at.X - Knob / 2) / (Width - Knob);
            Moved();
        }
    }
}
