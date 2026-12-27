using System;
using System.Windows;
using System.Windows.Media;

namespace Klaybou
{
    public enum Edge { Top, Bottom, Left, Right, Float }

    public class Island : Drawn
    {
        const double Ear = 12;
        static readonly Pen[] Shadow = MakeShadow();

        Rect panel;
        Edge edge;
        double radius, glow;
        Color tint;
        bool white;

        public Geometry Outline { get; private set; }

        public void Shape(Rect rect, Edge side, double r, Color color, double strength)
        {
            if (rect == panel && side == edge && r == radius && color == tint && strength == glow && white == Settings.White && Outline != null) return;
            panel = rect;
            edge = side;
            radius = r;
            tint = color;
            glow = strength;
            white = Settings.White;
            Outline = Build();
            InvalidateVisual();
        }

        Geometry Build()
        {
            if (edge == Edge.Float)
                return Ui.Rounded(panel, Math.Min(radius, panel.Height / 2));
            var sideways = edge == Edge.Left || edge == Edge.Right;
            var g = Attached(sideways ? panel.Height : panel.Width, sideways ? panel.Width : panel.Height);
            return Ui.Placed(g,
                edge == Edge.Top ? new Matrix(1, 0, 0, 1, panel.X, panel.Y)
                : edge == Edge.Bottom ? new Matrix(1, 0, 0, -1, panel.X, panel.Bottom)
                : edge == Edge.Left ? new Matrix(0, 1, 1, 0, panel.X, panel.Y)
                : new Matrix(0, 1, -1, 0, panel.Right, panel.Y));
        }

        StreamGeometry Attached(double w, double h)
        {
            var g = new StreamGeometry();
            var r = Math.Min(radius, h / 2);
            var corner = new Size(r, r);
            var ear = new Size(Ear, Ear);
            using (var c = g.Open())
            {
                c.BeginFigure(new Point(-Ear, -1), true, false);
                c.LineTo(new Point(-Ear, 0), true, false);
                c.ArcTo(new Point(0, Ear), ear, 0, false, SweepDirection.Clockwise, true, true);
                c.LineTo(new Point(0, h - r), true, true);
                c.ArcTo(new Point(r, h), corner, 0, false, Ui.Back, true, true);
                c.LineTo(new Point(w - r, h), true, true);
                c.ArcTo(new Point(w, h - r), corner, 0, false, Ui.Back, true, true);
                c.LineTo(new Point(w, Ear), true, true);
                c.ArcTo(new Point(w + Ear, 0), ear, 0, false, SweepDirection.Clockwise, true, true);
                c.LineTo(new Point(w + Ear, -1), true, false);
                c.Finish(true);
            }
            return g;
        }

        protected override void OnRender(DrawingContext dc)
        {
            if (Outline == null) return;
            var fade = ShadowFade();
            Action shadow = () => { foreach (var pen in Shadow) dc.DrawGeometry(null, pen, Outline); };
            if (fade == null) shadow();
            else Ui.Masked(dc, fade, new Rect(0, 0, Width, Height), shadow);
            dc.DrawGeometry(Look.Panel, null, Outline);
            if (glow > 0) Ui.Clipped(dc, Outline, () => dc.DrawEllipse(Ui.Glow(tint, (byte)(0x4A * glow)), null, new Point(panel.X + 92, panel.Y + (edge == Edge.Bottom ? 64 : 104)), 200, 130));
            dc.DrawGeometry(null, Look.Rim, Outline);
        }

        Brush ShadowFade()
        {
            if (edge == Edge.Float) return null;
            Point from = panel.TopLeft, to;
            if (edge == Edge.Bottom) from = panel.BottomLeft;
            if (edge == Edge.Right) from = panel.TopRight;
            to = from + (edge == Edge.Top ? new Vector(0, 36) : edge == Edge.Bottom ? new Vector(0, -36) : edge == Edge.Left ? new Vector(36, 0) : new Vector(-36, 0));
            return Ui.Gradient(from, to, true, new GradientStop(Colors.Transparent, 0), new GradientStop(Colors.Black, 1));
        }

        static Pen[] MakeShadow()
        {
            var pens = new Pen[9];
            for (var i = 0; i < pens.Length; i++)
                pens[i] = Ui.Pen(Look.Solid(Color.FromArgb((byte)(5 + i), 0, 0, 0)), (pens.Length - i) * 4, false);
            return pens;
        }
    }
}
