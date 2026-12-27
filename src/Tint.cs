using System;
using System.Windows;
using System.Windows.Media;

namespace Klaybou
{
    public static class Tint
    {
        public static Color From(double hue, double saturation, double lightness)
        {
            Func<double, byte> channel = n =>
            {
                var k = (n + hue / 30) % 12;
                return (byte)Math.Round(255 * (lightness - saturation * Math.Min(lightness, 1 - lightness) * Math.Max(-1, Math.Min(Math.Min(k - 3, 9 - k), 1))));
            };
            return Color.FromRgb(channel(0), channel(8), channel(4));
        }

        public static void Split(Color color, out double hue, out double saturation, out double lightness)
        {
            double r = color.R / 255.0, g = color.G / 255.0, b = color.B / 255.0, high = Math.Max(r, Math.Max(g, b)), low = Math.Min(r, Math.Min(g, b)), range = high - low;
            lightness = (high + low) / 2;
            saturation = range == 0 ? 0 : range / (1 - Math.Abs(2 * lightness - 1));
            hue = range == 0 ? 0 : 60 * (high == r ? ((g - b) / range + 6) % 6 : high == g ? (b - r) / range + 2 : (r - g) / range + 4);
        }

        public static GradientStop[] Bands(double saturation, double lightness)
        {
            var stops = new GradientStop[13];
            for (var i = 0; i < stops.Length; i++) stops[i] = new GradientStop(From(i * 30 % 360, saturation, lightness), i / 12.0);
            return stops;
        }

        public static Brush Rainbow(double saturation, double lightness, double slope) { return Ui.Gradient(new Point(0, 0), new Point(1, slope), false, Bands(saturation, lightness)); }
    }
}
