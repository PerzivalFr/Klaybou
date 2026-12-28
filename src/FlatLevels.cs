using System;
using System.Globalization;
using System.Windows;
using System.Windows.Media;

namespace Klaybou
{
    public static class FlatLevels
    {
        static readonly Brush Ink = Look.Solid(0xFF, 0x1A, 0x18, 0x17), Milk = Look.Solid(0xFF, 0xF4, 0xF2, 0xEC), Mist = Look.Solid(0xFF, 0xB4, 0xB8, 0xC2), Gold = Look.Solid(0xFF, 0xF2, 0xB9, 0x33), Amber = Look.Solid(0xFF, 0xC9, 0x86, 0x1C), Ruby = Look.Solid(0xFF, 0xC9, 0x2B, 0x3C), Wine = Look.Solid(0xFF, 0x8E, 0x1B, 0x2C);
        static readonly Brush Leaf = Look.Solid(0xFF, 0x5F, 0xB3, 0x4B), Wood = Look.Solid(0xFF, 0x9A, 0x62, 0x3A), Steel = Look.Solid(0xFF, 0x8D, 0x93, 0x9E), Dark = Look.Solid(0xFF, 0x3A, 0x3B, 0x45), Sky = Look.Solid(0xFF, 0x4F, 0xA8, 0xF0), Violet = Look.Solid(0xFF, 0x6A, 0x43, 0xC4), Fire = Look.Solid(0xFF, 0xF0, 0x6A, 0x1F);
        static readonly Brush Denim = Look.Solid(0xFF, 0x2F, 0x5F, 0xC4), Night = Look.Solid(0xFF, 0x4A, 0x4C, 0x5A), Ivory = Look.Solid(0xFF, 0xF3, 0xDF, 0xA8), Marble = Look.Solid(0xFF, 0xC9, 0xC6, 0xBE), Sand = Look.Solid(0xFF, 0xE0, 0xB0, 0x6A), Dune = Look.Solid(0xFF, 0xC9, 0x95, 0x4E), Blush = Look.Solid(0xFF, 0xF2, 0x8B, 0x9E), Hole = Look.Solid(0xFF, 0x08, 0x07, 0x0B);

        static Brush White { get { return Settings.White ? Mist : Milk; } }

        enum Face { Calm, Happy, Focused, Shades }

        class Sketch
        {
            readonly DrawingContext dc;
            readonly double x, y, size;

            public Sketch(DrawingContext dc, double x, double y, double size) { this.dc = dc; this.x = x; this.y = y; this.size = size; }

            public void Box(Brush brush, double left, double top, double width, double height) { dc.DrawRectangle(brush, null, new Rect(x + (left - 24) * size, y + (top - 40) * size, width * size, height * size)); }

            public void Shape(Brush brush, params double[] points) { FlatLevels.Shape(dc, brush, null, Place(points)); }

            public void Stroke(Brush brush, double width, params double[] points) { FlatLevels.Shape(dc, null, Ui.Pen(brush, width * size, true), Place(points)); }

            public void Dot(Brush brush, double left, double top, double radius) { dc.DrawEllipse(brush, null, new Point(x + (left - 24) * size, y + (top - 40) * size), radius * size, radius * size); }

            double[] Place(double[] points)
            {
                var placed = new double[points.Length];
                for (var i = 0; i < points.Length; i++) placed[i] = i % 2 == 0 ? x + (points[i] - 24) * size : y + (points[i] - 40) * size;
                return placed;
            }

            public void Claude(Brush skin, Face face, double left, double right, int step)
            {
                Box(skin, 10, 16, 28, 18);
                Box(skin, 5, left, 6, 5);
                Box(skin, 37, right, 6, 5);
                var legs = new[] { 12, 17, 28, 33 };
                for (var i = 0; i < legs.Length; i++) Box(skin, legs[i], 33, 3, step == 0 ? 7 : i % 2 == step - 1 ? 7 : 4);
                foreach (var eye in new[] { 16, 29 })
                {
                    if (face == Face.Happy) Stroke(Ink, 1.6, eye - 1, 25, eye + 1.5, 22, eye + 4, 25);
                    else if (face == Face.Shades) Box(Ink, eye - 2, 21, 7, 5);
                    else Box(Ink, eye, face == Face.Focused ? 23 : 21, 3, face == Face.Focused ? 3.5 : 6);
                }
                if (face == Face.Shades) Box(Ink, 14, 21, 20, 1.6);
            }

            public void Crown() { Shape(Gold, 16, 16, 16, 8, 20, 12, 24, 7, 28, 12, 32, 8, 32, 16); }
        }

        public static void Draw(DrawingContext dc, string clip, int beat, Brush skin)
        {
            var other = 1 - beat;
            Sketch me;
            switch (clip)
            {
                case "sprout":
                    me = new Sketch(dc, 20, 40, 0.68);
                    me.Stroke(Leaf, 2, 24, 16, 24, 8);
                    me.Shape(Leaf, 24, 9, 17, 4 + 2 * beat, 14, 7 + 2 * beat);
                    me.Shape(Leaf, 24, 9, 31, 4 + 2 * other, 34, 7 + 2 * other);
                    me.Claude(skin, Face.Calm, 24, 24, 0);
                    Coin(dc, 40, 36.5, 3.5);
                    break;
                case "balance":
                    Coin(dc, 24, 30.5, 9.5);
                    new Sketch(dc, 24 + beat, 21.5, 0.58).Claude(skin, Face.Calm, beat == 0 ? 15 : 26, beat == 0 ? 26 : 15, 1 + beat);
                    break;
                case "coffee":
                    new Sketch(dc, 20, 40, 0.95).Claude(skin, Face.Happy, 26, 20 - beat, 0);
                    dc.DrawEllipse(null, Ui.Pen(White, 1.4, true), new Point(45, 18 - beat), 1.8, 1.8);
                    dc.DrawRectangle(White, null, new Rect(37, 14 - beat, 7, 8));
                    Shape(dc, null, Ui.Pen(Steel, 1.2, true), 39 + beat, 11 - beat, 38 + 2 * beat, 9 - beat, 39 + beat, 7 - beat);
                    Shape(dc, null, Ui.Pen(Steel, 1.2, true), 42 + beat, 11 - beat, 41 + 2 * beat, 9 - beat, 42 + beat, 7 - beat);
                    break;
                case "jog":
                    me = new Sketch(dc, 21, 40 - 2 * beat, 0.95);
                    me.Claude(skin, Face.Happy, beat == 0 ? 18 : 27, beat == 0 ? 27 : 18, 1 + beat);
                    me.Box(Ruby, 9.5, 17, 29, 3.4);
                    Drop(dc, 42, 10 + 3 * beat);
                    Drop(dc, 45, 17 + 2 * beat);
                    foreach (var y in new[] { 26, 31, 36 }) dc.DrawRectangle(Steel, null, new Rect(41 + 2 * beat, y, y == 31 ? 6 : 4, 1.4));
                    break;
                case "desk":
                    me = new Sketch(dc, 24, 37, 0.85);
                    me.Stroke(Sky, 2.6, 9, 24, 9, 16, 15, 11, 33, 11, 39, 16, 39, 24);
                    me.Claude(skin, Face.Focused, 28, 28, 0);
                    dc.DrawRectangle(Wood, null, new Rect(2, 35, 44, 3));
                    foreach (var x in new[] { 5, 41 }) dc.DrawRectangle(Wood, null, new Rect(x, 37, 2.5, 5));
                    foreach (var x in new[] { 1.5, 34.5 })
                    {
                        dc.DrawRectangle(Dark, null, new Rect(x, 22, 12, 9));
                        dc.DrawRectangle(Dark, null, new Rect(x + 5, 31, 2, 4));
                        dc.DrawRectangle(Sky, null, new Rect(x + 1.5, 24 + 2 * beat, 7, 1.3));
                        dc.DrawRectangle(Sky, null, new Rect(x + 1.5, 26 + 2 * other, 4, 1.3));
                    }
                    dc.DrawRectangle(Dark, null, new Rect(17, 33, 14, 2));
                    dc.DrawRectangle(White, null, new Rect(12 + beat, 5 - beat, 4, 5));
                    dc.DrawRectangle(White, null, new Rect(33 - beat, 3 + 2 * beat, 4, 5));
                    break;
                case "blaze":
                    me = new Sketch(dc, 24, 37, 0.85);
                    me.Shape(Fire, 10, 17, 11, 6 + 3 * beat, 16, 11, 19, 1 + 2 * other, 24, 9, 28, 0 + 3 * beat, 32, 10, 37, 5 + 3 * other, 38, 17);
                    me.Shape(Gold, 14, 17, 16, 11 + 2 * other, 20, 14, 24, 7 + 2 * beat, 28, 14, 32, 10 + 2 * other, 34, 17);
                    me.Claude(skin, Face.Focused, beat == 0 ? 26 : 30, beat == 0 ? 30 : 26, 0);
                    dc.DrawRectangle(Wood, null, new Rect(4, 35, 40, 3));
                    foreach (var x in new[] { 7, 39 }) dc.DrawRectangle(Wood, null, new Rect(x, 37, 2.5, 5));
                    dc.DrawRectangle(Steel, null, new Rect(16, 27, 16, 8));
                    dc.DrawEllipse(Fire, null, new Point(24, 31), 1.6, 1.6);
                    break;
                case "piggy":
                    me = new Sketch(dc, 24, 40, 1);
                    me.Box(skin, 5, 16 + beat, 38, 19 - beat);
                    me.Box(skin, 1, 24, 5, 5);
                    me.Box(skin, 42, 24, 5, 5);
                    foreach (var x in new[] { 9, 15, 29, 35 }) me.Box(skin, x, 34, 4, 6);
                    foreach (var eye in new[] { 14, 31 }) me.Stroke(Ink, 1.6, eye - 1, 26, eye + 1.5, 23, eye + 4, 26);
                    me.Box(Ink, 19, 16 + beat, 10, 1.6);
                    Coin(dc, 24, beat == 0 ? 4 : 10, 3.6);
                    break;
                case "strong":
                    me = new Sketch(dc, 24, 40, 0.9);
                    me.Claude(skin, Face.Focused, 20, 20, 0);
                    me.Box(Gold, 9.5, 17, 29, 3);
                    foreach (var side in new[] { -1, 1 })
                    {
                        me.Box(skin, side < 0 ? 0 : 38, 19, 10, 7);
                        me.Box(skin, side < 0 ? -2 : 44, 8 - beat, 6, 14);
                        me.Dot(skin, side < 0 ? 6.5 : 41.5, 18, 3.6 + beat);
                    }
                    break;
                case "throne":
                    Throne(dc, 24, 40);
                    me = new Sketch(dc, 24, 35.5, 0.62);
                    me.Claude(skin, Face.Calm, 24, 24, 0);
                    me.Crown();
                    dc.DrawRectangle(Amber, null, new Rect(37.6, 14 - beat, 1.6, 18));
                    dc.DrawEllipse(Ruby, null, new Point(38.4, 13 - beat), 2.2, 2.2);
                    foreach (var at in new[] { new Point(5, 38), new Point(9, 38), new Point(7, 35), new Point(41, 38), new Point(45, 38), new Point(43, 35) }) Coin(dc, at.X, at.Y, 2.6);
                    Star(dc, beat == 0 ? 5 : 43, beat == 0 ? 27 : 8, 2.4);
                    break;
                case "vault":
                    me = new Sketch(dc, 24, 33 - beat * 0.6, 0.78);
                    me.Claude(skin, Face.Shades, beat == 0 ? 14 : 18, beat == 0 ? 18 : 14, 0);
                    me.Crown();
                    Shape(dc, Amber, null, 1, 41, 5, 34, 13, 30, 24, 28, 35, 30, 43, 34, 47, 41);
                    for (var row = 0; row < 3; row++) for (var i = 0; i < 6 + 2 * row; i++) Coin(dc, 24 + (i - (5 + 2 * row) / 2.0) * 5, 31.5 + 3.4 * row, 2.7);
                    Coin(dc, 6, 8 + 7 * beat, 2.4);
                    Coin(dc, 42, 14 - 7 * beat, 2.4);
                    Coin(dc, 36, 4 + 4 * beat, 2);
                    break;
                case "cosmos":
                    dc.DrawEllipse(null, Ui.Pen(White, 0.8, true), new Point(24, 26), 22, 7);
                    dc.DrawEllipse(Violet, null, new Point(24, 41), 15, 6);
                    Throne(dc, 24, 36);
                    me = new Sketch(dc, 24, 31.5, 0.62);
                    me.Claude(skin, Face.Calm, 24, 24, 0);
                    me.Crown();
                    Coin(dc, beat == 0 ? 2.8 : 5, beat == 0 ? 26 : 29.5, 2.6);
                    Coin(dc, beat == 0 ? 45.2 : 43, beat == 0 ? 26 : 22.5, 2.6);
                    Star(dc, 5, 8, 2 + beat);
                    Star(dc, 43, 6, 3 - beat);
                    Star(dc, 44, 40, 2 + beat);
                    break;
                case "rocket":
                    Shape(dc, Fire, null, 36, 27, 46 + 2 * beat, 32, 36, 36);
                    Shape(dc, Gold, null, 36, 29.4, 42 + 2 * beat, 32, 36, 34);
                    me = new Sketch(dc, 23, 27, 0.6);
                    me.Claude(skin, Face.Happy, beat == 0 ? 14 : 18, beat == 0 ? 18 : 14, 0);
                    me.Crown();
                    Shape(dc, Ruby, null, 28, 26, 37, 19, 37, 27);
                    Shape(dc, Ruby, null, 28, 37, 37, 44, 37, 36);
                    Shape(dc, Gold, null, 11, 26, 36, 26, 38, 32, 36, 38, 11, 38, 7, 32);
                    Shape(dc, Ruby, null, 13, 26, 1, 32, 13, 38);
                    foreach (var x in new[] { 20, 28 }) dc.DrawEllipse(Sky, Ui.Pen(Amber, 1, true), new Point(x, 32), 2.4, 2.4);
                    Star(dc, 5, 10, 2 + beat);
                    Star(dc, 43, 8, 3 - beat);
                    dc.DrawRectangle(White, null, new Rect(6 + 3 * beat, 20, 5, 1));
                    dc.DrawRectangle(White, null, new Rect(9 + 3 * beat, 42, 6, 1));
                    break;
                case "yacht":
                    dc.DrawEllipse(Sky, null, new Point(24, 40), 23, 4);
                    me = new Sketch(dc, 17, 31 - beat, 0.6);
                    me.Claude(skin, Face.Shades, beat == 0 ? 14 : 18, 24, 0);
                    me.Shape(Denim, 13, 16, 13, 12, 18, 9, 30, 9, 34, 12, 34, 16);
                    me.Box(White, 9, 15, 15, 2.6);
                    dc.DrawRectangle(Steel, null, new Rect(30, 23 - beat, 11, 8));
                    dc.DrawRectangle(Sky, null, new Rect(31.5, 25 - beat, 8, 2.6));
                    dc.DrawRectangle(Amber, null, new Rect(38, 9 - beat, 1.2, 14));
                    Shape(dc, Ruby, null, 39, 9 - beat, 46, 11 - beat + 1.5 * beat, 39, 14 - beat);
                    Shape(dc, White, null, 1, 31 - beat, 44, 31 - beat, 41, 40 - beat, 9, 40 - beat);
                    Shape(dc, Gold, null, 2, 32.4 - beat, 43.6, 32.4 - beat, 43, 34.2 - beat, 3.6, 34.2 - beat);
                    foreach (var x in new[] { 17, 23, 29 }) dc.DrawEllipse(Dark, null, new Point(x, 37 - beat), 1.2, 1.2);
                    foreach (var x in new[] { 6, 20, 34 }) dc.DrawEllipse(Milk, null, new Point(x + 3 * beat, 41), 3.4, 1.1);
                    break;
                case "limo":
                    me = new Sketch(dc, 24, 26, 0.62);
                    me.Claude(skin, Face.Happy, beat == 0 ? 13 : 19, beat == 0 ? 19 : 13, 0);
                    me.Box(Night, 17, 3, 14, 11);
                    me.Box(Ruby, 17, 10, 14, 3);
                    me.Box(Night, 12, 13, 24, 3);
                    Shape(dc, Night, null, 9, 31, 12, 22.5, 37, 22.5, 41, 31);
                    foreach (var x in new[] { 13.5, 21.5, 29.5 }) dc.DrawRectangle(Sky, null, new Rect(x, 24.4, 6.4, 4.6));
                    dc.DrawRectangle(Night, null, new Rect(1, 29.5, 46, 7.5));
                    dc.DrawRectangle(Gold, null, new Rect(1, 32, 46, 1.2));
                    dc.DrawRectangle(Gold, null, new Rect(1, 30, 2, 2.4));
                    foreach (var x in new[] { 10, 38 })
                    {
                        dc.DrawEllipse(Dark, null, new Point(x, 37.5), 4, 4);
                        dc.DrawEllipse(Gold, null, new Point(x, 37.5), 2.4, 2.4);
                        dc.DrawLine(Ui.Pen(Dark, 1, true), new Point(x - 1.8 * other, 37.5 - 1.8 * beat), new Point(x + 1.8 * other, 37.5 + 1.8 * beat));
                    }
                    foreach (var x in new[] { 3, 19, 35 }) dc.DrawRectangle(Steel, null, new Rect(x + 4 * beat, 42.4, 8, 1));
                    Coin(dc, 7, 14 - 5 * beat, 2.4);
                    Coin(dc, 41, 9 + 5 * beat, 2.4);
                    Coin(dc, 13, 5 + 5 * beat, 2);
                    break;
                case "dragon":
                    foreach (var side in new[] { -1, 1 })
                    {
                        var lift = 4 * beat;
                        Shape(dc, Ruby, null, 24 + side * 5, 20, 24 + side * 12, 7 + lift, 24 + side * 22, 4 + lift, 24 + side * 19, 12 + lift, 24 + side * 23, 17 + lift, 24 + side * 18, 20 + lift * 0.5, 24 + side * 19, 26, 24 + side * 8, 27);
                        Shape(dc, null, Ui.Pen(Wine, 1, true), 24 + side * 6, 21, 24 + side * 12, 7 + lift, 24 + side * 22, 4 + lift);
                    }
                    me = new Sketch(dc, 24, 34, 0.72);
                    me.Shape(Ivory, 13, 17, 9, 8, 18, 16);
                    me.Shape(Ivory, 35, 17, 39, 8, 30, 16);
                    me.Shape(Wine, 21, 16, 24, 10, 27, 16);
                    me.Claude(skin, Face.Focused, 22, 22, 0);
                    Mound(dc);
                    Shape(dc, Fire, null, 22, 27.5, 14, 25 - beat, 6, 24, 1 + 2 * beat, 29, 6, 34, 14, 31 + beat);
                    Shape(dc, Gold, null, 20, 28, 13, 27, 7 + beat, 29, 13, 31);
                    break;
                case "volcano":
                    me = new Sketch(dc, 24, 22 - 2 * beat, 0.6);
                    me.Claude(skin, Face.Happy, beat == 0 ? 13 : 18, beat == 0 ? 18 : 13, 0);
                    me.Crown();
                    Shape(dc, Fire, null, 18, 27, 17 + beat, 21 - 2 * beat, 31 - beat, 21 - 2 * beat, 30, 27);
                    Shape(dc, Gold, null, 21, 27, 20.5, 22 - 2 * beat, 27.5, 22 - 2 * beat, 27, 27);
                    Shape(dc, Night, null, 15, 26, 33, 26, 46, 43, 2, 43);
                    Shape(dc, Fire, null, 17, 26, 31, 26, 30, 28.5, 27, 28, 28, 36, 25, 36, 24, 29, 21, 28.5, 18, 40, 14.5, 40, 18, 28);
                    Coin(dc, 9 - beat, 14 + 6 * beat, 2.5);
                    Coin(dc, 39 + beat, 12 + 6 * beat, 2.5);
                    Coin(dc, 5, 27 + 4 * beat, 2);
                    Coin(dc, 43, 25 + 4 * beat, 2);
                    dc.DrawEllipse(Fire, null, new Point(12, 6 + 3 * other), 1.7, 1.7);
                    dc.DrawEllipse(Fire, null, new Point(37, 4 + 3 * beat), 1.7, 1.7);
                    break;
                case "monument":
                    dc.DrawRectangle(White, null, new Rect(14, 31, 30, 3));
                    dc.DrawRectangle(Marble, null, new Rect(16, 34, 26, 6));
                    dc.DrawRectangle(White, null, new Rect(12, 40, 34, 3));
                    dc.DrawRectangle(Gold, null, new Rect(24, 35.5, 10, 3));
                    me = new Sketch(dc, 29, 31, 0.78);
                    me.Claude(Gold, Face.Calm, 13, 26, 0);
                    me.Crown();
                    me.Box(Amber, 5.5, 5, 4, 8);
                    me.Shape(Fire, 4, 5, 7.5, -4 + 2 * beat, 11, 5);
                    me.Shape(Ivory, 6, 5, 7.5, 0 + 2 * beat, 9, 5);
                    new Sketch(dc, 7, 43 - 2 * beat, 0.3).Claude(skin, Face.Happy, 14, 14, 0);
                    foreach (var bit in new[] { new Point(4, 10), new Point(43, 7), new Point(18, 5), new Point(45, 22), new Point(3, 24) }) dc.DrawRectangle(bit.X > 20 ? Ruby : Sky, null, new Rect(bit.X, bit.Y + 5 * beat, 2, 1.4));
                    Star(dc, 42, 14, 2 + beat);
                    break;
                case "pharaoh":
                    dc.DrawEllipse(Gold, null, new Point(40, 7), 4.4 + 0.5 * beat, 4.4 + 0.5 * beat);
                    for (var row = 0; row < 6; row++) dc.DrawRectangle(row == 0 ? Gold : row % 2 == 0 ? Sand : Dune, null, new Rect(12 - 2.6 * (row + 1), 14 + 4.2 * row, 5.2 * (row + 1), 4.3));
                    dc.DrawEllipse(Sand, null, new Point(24, 42), 23, 5);
                    me = new Sketch(dc, 26, 40, 0.85);
                    me.Claude(skin, Face.Calm, beat == 0 ? 24 : 18, 22, 0);
                    me.Shape(Gold, 6, 33, 9, 14, 14, 9, 34, 9, 39, 14, 42, 33, 36, 33, 36, 18, 12, 18, 12, 33);
                    foreach (var y in new[] { 20, 25, 30 })
                    {
                        me.Box(Denim, 8, y, 4, 2.2);
                        me.Box(Denim, 36, y, 4, 2.2);
                    }
                    foreach (var x in new[] { 16, 22.6, 29 }) me.Box(Denim, x, 9, 2.8, 9);
                    me.Dot(Ruby, 24, 13.5, 1.9);
                    me.Box(Denim, 22.5, 32, 3, 5);
                    dc.DrawRectangle(Gold, null, new Rect(43, 20 - beat, 1.7, 20));
                    Shape(dc, null, Ui.Pen(Denim, 1.7, true), 43.8, 21 - beat, 43.8, 16.5 - beat, 40.6, 16.5 - beat, 40.6, 19 - beat);
                    break;
                case "zen":
                    dc.DrawEllipse(null, Ui.Pen(Gold, 1.4, true), new Point(24, 21), 17 + 0.6 * beat, 17 + 0.6 * beat);
                    for (var k = 0; k < 12; k++)
                    {
                        double turn = Math.PI * (k + 0.5 * beat) / 6, cos = Math.Cos(turn), sin = Math.Sin(turn);
                        dc.DrawLine(Ui.Pen(Amber, 1.2, true), new Point(24 + 19.4 * cos, 21 + 19.4 * sin), new Point(24 + 22 * cos, 21 + 22 * sin));
                    }
                    me = new Sketch(dc, 24, 37 - beat, 0.72);
                    me.Box(skin, 10, 16, 28, 18);
                    me.Box(skin, 5, 27, 6, 5);
                    me.Box(skin, 37, 27, 6, 5);
                    foreach (var eye in new[] { 15, 28 }) me.Box(Ink, eye, 25, 5, 1.6);
                    dc.DrawEllipse(null, Ui.Pen(Gold, 1.5, true), new Point(24, 15 - beat), 5.6, 1.6);
                    foreach (var x in new[] { 8, 16, 24, 32, 40 }) dc.DrawEllipse(Blush, null, new Point(x, 36 + Math.Abs(x - 24) * 0.05 - beat), 4.6, 3.6);
                    foreach (var x in new[] { 12, 20, 28, 36 }) dc.DrawEllipse(Ruby, null, new Point(x, 38.6 - beat), 4.6, 2.8);
                    dc.DrawEllipse(Sky, null, new Point(beat == 0 ? 5 : 8, beat == 0 ? 17 : 11), 2.6, 2.6);
                    dc.DrawEllipse(Leaf, null, new Point(beat == 0 ? 42 : 44, beat == 0 ? 28 : 22), 2, 2);
                    dc.DrawEllipse(Fire, null, new Point(beat == 0 ? 39 : 34, beat == 0 ? 8 : 5), 2.2, 2.2);
                    break;
                case "blackhole":
                    dc.DrawEllipse(null, Ui.Pen(Violet, 2, true), new Point(24, 32), 22.5, 8);
                    dc.DrawEllipse(null, Ui.Pen(Ruby, 2.4, true), new Point(24, 32), 19, 6.4);
                    dc.DrawEllipse(null, Ui.Pen(Fire, 2.4, true), new Point(24, 32), 15.4, 4.8);
                    me = new Sketch(dc, 24, 23 - beat, 0.6);
                    me.Claude(skin, Face.Focused, beat == 0 ? 13 : 18, beat == 0 ? 18 : 13, 0);
                    me.Crown();
                    dc.DrawEllipse(Hole, Ui.Pen(Gold, 1.6, true), new Point(24, 31), 9, 9);
                    Shape(dc, null, Ui.Pen(Gold, 2, true), 11.5, 33, 16, 35.4, 24, 36.4, 32, 35.4, 36.5, 33);
                    foreach (var coin in beat == 0 ? new[] { new Point(3, 30), new Point(12, 38), new Point(37, 37), new Point(41, 27) } : new[] { new Point(6, 35.5), new Point(19, 39), new Point(42, 34), new Point(35, 26.5) }) Coin(dc, coin.X, coin.Y, 2.2);
                    Star(dc, 6, 9, 2 + beat);
                    Star(dc, 42, 11, 3 - beat);
                    break;
                case "hourglass":
                    dc.DrawEllipse(null, Ui.Pen(Gold, 1.8, true), new Point(24, 22), 20.5, 20.5);
                    for (var k = 0; k < 12; k++)
                    {
                        double turn = Math.PI * k / 6, cos = Math.Cos(turn), sin = Math.Sin(turn);
                        dc.DrawLine(Ui.Pen(Amber, 1.2, true), new Point(24 + 17.6 * cos, 22 + 17.6 * sin), new Point(24 + 19 * cos, 22 + 19 * sin));
                    }
                    dc.DrawLine(Ui.Pen(Ruby, 1.6, true), new Point(24, 22), beat == 0 ? new Point(24, 6) : new Point(37, 13));
                    foreach (var y in new[] { 5.5, 39 }) dc.DrawRectangle(Amber, null, new Rect(11, y, 26, 3.4));
                    foreach (var x in new[] { 12.5, 33.7 }) dc.DrawRectangle(Gold, null, new Rect(x, 8.5, 1.8, 31));
                    me = new Sketch(dc, 24, 39 - beat, 0.62);
                    me.Claude(skin, Face.Calm, beat == 0 ? 20 : 15, beat == 0 ? 15 : 20, 0);
                    me.Box(Dark, 17, 4, 14, 11);
                    me.Box(Ruby, 17, 11, 14, 3);
                    me.Box(Dark, 12, 14, 24, 2.5);
                    dc.DrawEllipse(null, Ui.Pen(Gold, 1.1, true), new Point(28.1, 29.2 - beat), 2.8, 2.8);
                    break;
                case "abyss":
                    dc.DrawEllipse(Denim, null, new Point(24, 42), 22, 5);
                    foreach (var x in new[] { 5.0, 9, 39, 43 }) Shape(dc, null, Ui.Pen(x < 20 ? Ruby : Violet, 1.8, true), x, 42, x + (x < 20 ? -1.4 : 1.4), 34, x + (beat == 0 ? 1 : -1), 27);
                    Shape(dc, Blush, null, 10, 39, 13, 28, 24, 24, 35, 28, 38, 39);
                    me = new Sketch(dc, 23, 37 - beat, 0.72);
                    me.Claude(skin, Face.Calm, beat == 0 ? 20 : 15, 18, 0);
                    me.Crown();
                    Shape(dc, null, Ui.Pen(Gold, 1.5, true), 38, 38 - beat, 38, 13 - beat);
                    Shape(dc, null, Ui.Pen(Gold, 1.5, true), 34.4, 10 - beat, 34.4, 15 - beat, 41.6, 15 - beat, 41.6, 10 - beat);
                    dc.DrawLine(Ui.Pen(Gold, 1.5, true), new Point(38, 14 - beat), new Point(38, 8 - beat));
                    double swim = beat * 3;
                    dc.DrawEllipse(Fire, null, new Point(9 + swim, 14), 3, 1.9);
                    Shape(dc, Fire, null, 6.6 + swim, 14, 3.8 + swim, 12, 3.8 + swim, 16);
                    foreach (var bubble in new[] { new Point(17, 9), new Point(30, 6), new Point(4, 24), new Point(44, 21) }) dc.DrawEllipse(Sky, null, new Point(bubble.X, bubble.Y - 2 * beat), 1.3, 1.3);
                    break;
                case "lab":
                    foreach (var x in new[] { 5.0, 43 })
                    {
                        dc.DrawRectangle(Dark, null, new Rect(x - 2, 15, 4, 24));
                        foreach (var y in new[] { 20, 25, 30 }) dc.DrawRectangle(Amber, null, new Rect(x - 2.8, y, 5.6, 1.4));
                        dc.DrawEllipse(Gold, null, new Point(x, 13), 3.6, 3.6);
                    }
                    if (beat == 0) Shape(dc, null, Ui.Pen(Sky, 1.6, true), 8, 12, 14, 7, 19, 11, 25, 4, 31, 10, 36, 6, 40, 12);
                    else Shape(dc, null, Ui.Pen(Sky, 1.6, true), 8, 12, 13, 13, 18, 5, 24, 10, 30, 3, 35, 11, 40, 12);
                    me = new Sketch(dc, 24, 38 - beat, 0.74);
                    foreach (var x in new[] { 12, 17, 22, 27, 32 }) me.Shape(White, x - 1, 17, x + 2, 7 + Math.Abs(x - 22) * 0.4, x + 5, 17);
                    me.Claude(skin, Face.Calm, beat == 0 ? 13 : 18, beat == 0 ? 18 : 13, 0);
                    me.Box(White, 10, 29, 28, 5);
                    foreach (var x in new[] { 17.5, 30.5 }) dc.DrawEllipse(null, Ui.Pen(Amber, 1.4, true), new Point(24 + (x - 24) * 0.74, 26.2 - beat), 3.4, 3.4);
                    dc.DrawRectangle(Wood, null, new Rect(6, 38, 36, 3.4));
                    foreach (var x in new[] { 9, 36 }) dc.DrawRectangle(Wood, null, new Rect(x, 41, 3, 4));
                    dc.DrawEllipse(Leaf, null, new Point(11, 35), 3.2, 3.2);
                    dc.DrawRectangle(White, null, new Rect(10, 28.6, 2, 4));
                    dc.DrawEllipse(Violet, null, new Point(37, 35), 3.2, 3.2);
                    dc.DrawRectangle(White, null, new Rect(36, 28.6, 2, 4));
                    dc.DrawEllipse(Leaf, null, new Point(11, 26 - 3 * beat), 1.2, 1.2);
                    dc.DrawEllipse(Violet, null, new Point(37, 24 - 2 * beat), 1.2, 1.2);
                    break;
                case "colossus":
                    dc.DrawEllipse(Leaf, null, new Point(24, 42), 22.5, 4.6);
                    foreach (var tower in new[] { new Rect(3, 22, 5, 19), new Rect(8.6, 28, 4.4, 13), new Rect(40, 20, 5, 21), new Rect(35.4, 27, 4.2, 14) })
                    {
                        dc.DrawRectangle(tower.Width == 5 ? Steel : Wood, null, tower);
                        for (var y = tower.Y + 2; y < tower.Y + tower.Height - 3; y += 3.6) foreach (var x in new[] { 0.9, 2.6 }) dc.DrawRectangle(Ivory, null, new Rect(tower.X + x, y, 1, 1.5));
                    }
                    me = new Sketch(dc, 24, 40, 0.98);
                    me.Shape(Ruby, 12, 17, 36, 17, 41, 38, 7, 38);
                    me.Claude(skin, Face.Focused, beat == 0 ? 25 : 20, beat == 0 ? 20 : 25, 1 + beat);
                    me.Box(Dark, 10, 29.5, 28, 4.5);
                    me.Dot(Gold, 24, 31.7, 4);
                    me.Dot(Ruby, 24, 31.7, 1.6);
                    foreach (var plane in new[] { new Point(9 + 4 * beat, 8), new Point(39 - 4 * beat, 11) })
                    {
                        dc.DrawEllipse(White, null, plane, 3.4, 1.1);
                        dc.DrawRectangle(Ruby, null, new Rect(plane.X - 0.8, plane.Y - 2.6, 1.6, 5.2));
                    }
                    break;
                case "storm":
                    me = new Sketch(dc, 24, 34 - beat, 0.76);
                    me.Shape(Ruby, 12, 17, 36, 17, 42, 40, 6, 40);
                    me.Claude(skin, Face.Calm, beat == 0 ? 14 : 18, 22, 0);
                    me.Shape(Wood, 10, 24, 14, 28, 34, 28, 38, 24, 38, 32, 24, 40, 10, 32);
                    me.Shape(White, 13, 14, 7, 11, 7, 4, 15, 10);
                    me.Shape(White, 35, 14, 41, 11, 41, 4, 33, 10);
                    me.Shape(Steel, 13, 16, 14, 9, 24, 6, 34, 9, 35, 16);
                    me.Box(Gold, 12, 14.5, 24, 2.5);
                    double raised = beat == 0 ? 0 : 3;
                    dc.DrawLine(Ui.Pen(Wood, 1.8, true), new Point(10, 22 + raised), new Point(8, 10 + raised));
                    dc.DrawRectangle(Mist, null, new Rect(3, 4.5 + raised, 10, 6.5));
                    foreach (var puff in new[] { new Point(9, 37), new Point(17, 35.5), new Point(25, 37), new Point(33, 35.5), new Point(40, 37) }) dc.DrawEllipse(puff.Y > 36 ? Steel : Night, null, puff, 6.4, 4.2);
                    var spark = beat == 0 ? 14.0 : 31;
                    Shape(dc, Gold, null, spark, 40, spark + 4, 40, spark + 1.8, 43, spark + 4.4, 43, spark - 0.6, 48, spark + 0.6, 44.4, spark - 1.8, 44.4);
                    Star(dc, 40, 8, 2 + beat);
                    break;
                case "phoenix":
                    double flap = beat == 0 ? 0 : 4;
                    foreach (var side in new[] { -1, 1 })
                    {
                        Shape(dc, Ruby, null, 24 + side * 8, 26, 24 + side * 14, 4 + flap, 24 + side * 18, 10 + flap, 24 + side * 22, 11 + flap, 24 + side * 21, 19 + flap, 24 + side * 22, 25, 24 + side * 9, 30);
                        Shape(dc, Fire, null, 24 + side * 8, 26, 24 + side * 14, 9 + flap, 24 + side * 19, 16 + flap, 24 + side * 18.6, 24, 24 + side * 9, 29);
                        Shape(dc, Gold, null, 24 + side * 8, 26, 24 + side * 14, 15 + flap, 24 + side * 16, 23, 24 + side * 9, 28);
                    }
                    Shape(dc, Fire, null, 19, 32, 13, 44, 20, 39, 24, 46, 28, 39, 35, 44, 29, 32);
                    Shape(dc, Gold, null, 21, 32, 19, 40, 24, 37, 29, 40, 27, 32);
                    me = new Sketch(dc, 24, 36 - beat, 0.66);
                    me.Shape(Fire, 14, 17, 16, 7, 20, 11, 24, 2, 28, 11, 32, 7, 34, 17);
                    me.Shape(Gold, 19, 17, 21, 11, 24, 7, 27, 11, 29, 17);
                    me.Claude(skin, Face.Calm, beat == 0 ? 14 : 20, beat == 0 ? 14 : 20, 0);
                    me.Shape(Gold, 22, 26, 26, 26, 24, 30);
                    foreach (var ember in new[] { new Point(6, 36), new Point(42, 34), new Point(12, 42), new Point(37, 41) }) dc.DrawEllipse(Fire, null, new Point(ember.X, ember.Y - 3 * beat), 1.1, 1.4);
                    break;
                case "diamond":
                    dc.DrawEllipse(Dark, null, new Point(24, 42), 21, 4.6);
                    foreach (var gem in new[] { new[] { 6.0, 20, 3 }, new[] { 12.0, 11, 3.4 }, new[] { 19.0, 6, 3.2 }, new[] { 25.0, 2, 3.8 }, new[] { 31.5, 7, 3.2 }, new[] { 37.0, 12, 3.4 }, new[] { 42.5, 21, 2.8 } })
                    {
                        var tint = (int)gem[0] % 3 == 0 ? Sky : (int)gem[0] % 3 == 1 ? Blush : Violet;
                        Shape(dc, tint, null, gem[0], gem[1], gem[0] + gem[2], gem[1] + 5, gem[0] + gem[2] * 0.8, 42, gem[0] - gem[2] * 0.8, 42, gem[0] - gem[2], gem[1] + 5);
                        Shape(dc, White, null, gem[0], gem[1], gem[0] + gem[2] * 0.3, gem[1] + 5, gem[0], 34, gem[0] - gem[2] * 0.3, gem[1] + 5);
                    }
                    me = new Sketch(dc, 24, 42 - beat, 0.76);
                    me.Claude(skin, Face.Calm, beat == 0 ? 20 : 16, beat == 0 ? 16 : 20, 0);
                    me.Shape(Sky, 14, 16.5, 16.5, 9, 19, 16.5);
                    me.Shape(Blush, 20, 16.5, 24, 4, 28, 16.5);
                    me.Shape(Sky, 29, 16.5, 31.5, 9, 34, 16.5);
                    me.Shape(Blush, 20.5, 28, 27.5, 28, 29, 30, 24, 35, 19, 30);
                    Star(dc, beat == 0 ? 9 : 14, 14, 3);
                    Star(dc, beat == 0 ? 39 : 34, 10, 3);
                    break;
                case "portal":
                    dc.DrawEllipse(Hole, Ui.Pen(Violet, 3, true), new Point(24, 22), 20, 20);
                    dc.DrawEllipse(null, Ui.Pen(Blush, 1.4, true), new Point(24, 22), 16.4, 16.4);
                    dc.DrawEllipse(null, Ui.Pen(Sky, 1.6, true), new Point(24, 22), 12.6, 12.6);
                    dc.DrawEllipse(null, Ui.Pen(Violet, 1.4, true), new Point(24, 22), 8.4, 8.4);
                    for (var k = 0; k < 6; k++)
                    {
                        var turn = Math.PI * (k + 0.5 * beat) / 3;
                        dc.DrawEllipse(k % 2 == 0 ? Sky : Blush, null, new Point(24 + 20 * Math.Cos(turn), 22 + 20 * Math.Sin(turn)), 2, 2);
                    }
                    Coin(dc, beat == 0 ? 15 : 18, beat == 0 ? 12 : 16, 2.2);
                    Coin(dc, beat == 0 ? 35 : 32, beat == 0 ? 15 : 18, 2);
                    me = new Sketch(dc, 24, 45 - beat, 0.72);
                    me.Shape(Ruby, 12, 17, 36, 17, 42, 40, 6, 40);
                    me.Claude(skin, Face.Calm, beat == 0 ? 14 : 18, 18, 0);
                    me.Shape(Violet, 16, 15, 25, 1, 29, 4, 32, 15);
                    me.Box(Violet, 10, 14.5, 28, 2.5);
                    me.Box(Gold, 16, 12, 16, 2.5);
                    dc.DrawEllipse(null, Ui.Pen(Gold, 1.4, true), new Point(38, 17 - beat), 2.4, 2.4);
                    dc.DrawLine(Ui.Pen(Gold, 1.6, true), new Point(38, 19.6 - beat), new Point(38, 30 - beat));
                    Shape(dc, null, Ui.Pen(Gold, 1.4, true), 38, 28.6 - beat, 40.6, 28.6 - beat);
                    break;
                case "worlds":
                    dc.DrawEllipse(Denim, null, new Point(24, 35), 12.4, 12.4);
                    double drift = beat * 2;
                    Shape(dc, Leaf, null, 15 + drift, 30, 20 + drift, 27, 23 + drift, 31, 20 + drift, 35, 21 + drift, 40, 17 + drift, 39);
                    Shape(dc, Leaf, null, 27 + drift, 32, 32 + drift, 31, 33.6, 37, 29 + drift, 41, 27 + drift, 37);
                    dc.DrawEllipse(White, null, new Point(24, 24), 5.4, 1.9);
                    me = new Sketch(dc, 24, 24 - beat, 0.56);
                    me.Shape(Ruby, 12, 17, 36, 17, 42, 40, 6, 40);
                    me.Claude(skin, Face.Happy, 13, 13, 0);
                    me.Crown();
                    dc.DrawEllipse(Fire, null, beat == 0 ? new Point(6, 12) : new Point(5, 17), 2.8, 2.8);
                    dc.DrawEllipse(Sky, null, beat == 0 ? new Point(42, 9) : new Point(43, 14), 2.4, 2.4);
                    var ringed = beat == 0 ? new Point(39, 21) : new Point(37, 4);
                    dc.DrawEllipse(Sand, null, ringed, 3, 3);
                    dc.DrawEllipse(null, Ui.Pen(Amber, 1, true), ringed, 5, 1.4);
                    dc.DrawEllipse(Violet, null, beat == 0 ? new Point(9, 4) : new Point(13, 2.6), 2, 2);
                    Star(dc, 5, 28, 2 + beat);
                    Star(dc, 43, 30, 3 - beat);
                    break;
                case "search":
                    foreach (var spot in new[] { new Point(29, 41), new Point(34, 41), new Point(39, 41), new Point(44, 41), new Point(31.5, 38), new Point(36.5, 38), new Point(41.5, 38), new Point(34, 35), new Point(39, 35) }) Coin(dc, spot.X, spot.Y, 2.6);
                    me = new Sketch(dc, beat == 0 ? 16 : 18, 43.5, 0.8);
                    me.Claude(skin, beat == 0 ? Face.Focused : Face.Calm, beat == 0 ? 13 : 18, beat == 0 ? 18 : 14, 0);
                    double hand = beat == 0 ? 32 : 34, high = beat == 0 ? 0 : -3;
                    dc.DrawLine(Ui.Pen(Wood, 2.4, true), new Point(hand, 27 + high), new Point(hand + 1.4, 20 + high));
                    dc.DrawEllipse(Sky, Ui.Pen(Gold, 2, true), new Point(hand + 3, 13.6 + high), 6.2, 6.2);
                    dc.DrawLine(Ui.Pen(White, 1.4, true), new Point(hand, 12.6 + high), new Point(hand + 2.2, 10 + high));
                    foreach (var coin in beat == 0 ? new[] { new Point(44, 28), new Point(26, 9) } : new[] { new Point(45, 19), new Point(24, 14) }) Coin(dc, coin.X, coin.Y, 2.2);
                    Star(dc, beat == 0 ? 45 : 6, beat == 0 ? 8 : 12, 2 + beat);
                    break;
                case "temple":
                    for (var k = 0; k < 16; k++)
                    {
                        double turn = Math.PI * (k + 0.5 * beat) / 8, cos = Math.Cos(turn), sin = Math.Sin(turn);
                        dc.DrawLine(Ui.Pen(k % 2 == 0 ? Gold : Amber, 1.5, true), new Point(24 + 14 * cos, 18 + 14 * sin), new Point(24 + 20 * cos, 18 + 20 * sin));
                    }
                    dc.DrawEllipse(null, Ui.Pen(Gold, 1.6, true), new Point(24, 18), 12, 12);
                    foreach (var x in new[] { 6, 38 })
                    {
                        dc.DrawRectangle(Marble, null, new Rect(x, 16, 4, 22));
                        dc.DrawRectangle(Gold, null, new Rect(x - 1, 14, 6, 2.4));
                        dc.DrawRectangle(Gold, null, new Rect(x - 1, 36, 6, 2.4));
                    }
                    dc.DrawRectangle(White, null, new Rect(9, 36, 30, 2.6));
                    dc.DrawRectangle(Marble, null, new Rect(5, 38.4, 38, 3));
                    foreach (var x in new[] { 7, 16, 25, 34, 42 }) dc.DrawEllipse(White, null, new Point(x, 43), 6, 3);
                    me = new Sketch(dc, 24, 35 - beat, 0.7);
                    me.Shape(White, 12, 24, 1, 20, 2, 8, 9, 13, 14, 20);
                    me.Shape(White, 36, 24, 47, 20, 46, 8, 39, 13, 34, 20);
                    me.Claude(skin, Face.Happy, beat == 0 ? 14 : 18, beat == 0 ? 18 : 14, 0);
                    me.Crown();
                    dc.DrawEllipse(null, Ui.Pen(Gold, 1.4, true), new Point(24, 8 - beat), 6, 1.7);
                    foreach (var coin in beat == 0 ? new[] { new Point(3, 10), new Point(44, 8), new Point(13, 30), new Point(35, 28) } : new[] { new Point(4, 16), new Point(43, 13), new Point(12, 33), new Point(36, 32) }) Coin(dc, coin.X, coin.Y, 2.1);
                    break;
            }
        }

        static void Mound(DrawingContext dc)
        {
            Shape(dc, Amber, null, 1, 43, 4, 37, 12, 33, 24, 31.5, 36, 33, 44, 37, 47, 43);
            for (var row = 0; row < 3; row++) for (var i = 0; i < 6 + 2 * row; i++) Coin(dc, 24 + (i - (5 + 2 * row) / 2.0) * 5, 34 + 3.4 * row, 2.7);
        }

        static void Throne(DrawingContext dc, double x, double bottom)
        {
            Shape(dc, Gold, null, x - 13, bottom, x - 13, bottom - 31, x, bottom - 38, x + 13, bottom - 31, x + 13, bottom);
            dc.DrawRectangle(Wine, null, new Rect(x - 10, bottom - 28, 20, 20));
            dc.DrawEllipse(Ruby, null, new Point(x, bottom - 32), 2, 2);
            foreach (var side in new[] { -13, 13 }) dc.DrawEllipse(Gold, null, new Point(x + side, bottom - 32), 2.4, 2.4);
            dc.DrawRectangle(Ruby, null, new Rect(x - 11, bottom - 8, 22, 3.4));
            foreach (var side in new[] { -15.5, 11.5 }) dc.DrawRectangle(Amber, null, new Rect(x + side, bottom - 15, 4, 15));
        }

        static void Coin(DrawingContext dc, double x, double y, double radius)
        {
            dc.DrawEllipse(Amber, null, new Point(x, y), radius, radius);
            dc.DrawEllipse(Gold, null, new Point(x, y), radius * 0.74, radius * 0.74);
        }

        static void Star(DrawingContext dc, double x, double y, double radius)
        {
            var thin = radius * 0.24;
            Shape(dc, White, null, x, y - radius, x + thin, y - thin, x + radius, y, x + thin, y + thin, x, y + radius, x - thin, y + thin, x - radius, y, x - thin, y - thin);
        }

        static void Drop(DrawingContext dc, double x, double y)
        {
            Shape(dc, Sky, null, x, y - 2.6, x + 1.5, y, x - 1.5, y);
            dc.DrawEllipse(Sky, null, new Point(x, y + 0.2), 1.5, 1.5);
        }

        static void Shape(DrawingContext dc, Brush brush, Pen pen, params double[] points)
        {
            Func<double, string> number = v => v.ToString("0.###", CultureInfo.InvariantCulture);
            var path = "";
            for (var i = 0; i < points.Length; i += 2) path += (i == 0 ? "M" : " L") + number(points[i]) + "," + number(points[i + 1]);
            dc.DrawGeometry(brush, pen, Ui.Path(path + (brush == null ? "" : " Z")));
        }
    }
}
