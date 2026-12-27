using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Klaybou
{
    // Ni WPF ni Avalonia n'écrivent de GIF animé qui tourne en boucle.
    public static class Gif
    {
        const int Colors = 256, Spread = 10;
        static readonly int[] Bayer = { 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 };

        class Box
        {
            public List<int> Keys;
            public long Weight;
            public int Axis, Width;
        }

        public static byte[] Encode(IList<byte[]> frames, int width, int height, int hundredths)
        {
            var palette = Palette(frames);
            var nearest = new int[1 << 18];
            var output = new MemoryStream();
            var writer = new BinaryWriter(output);
            writer.Write(new[] { 'G', 'I', 'F', '8', '9', 'a' });
            writer.Write((ushort)width);
            writer.Write((ushort)height);
            writer.Write(new byte[] { 0xF7, 0, 0 });
            foreach (var color in palette) writer.Write(new[] { (byte)(color >> 16), (byte)(color >> 8), (byte)color });
            writer.Write(new byte[] { 0x21, 0xFF, 11 });
            writer.Write("NETSCAPE2.0".ToCharArray());
            writer.Write(new byte[] { 3, 1, 0, 0, 0 });

            byte[] before = null;
            foreach (var pixels in frames)
            {
                var now = Indexes(pixels, width, height, palette, nearest);
                int left = 0, top = 0, right = width, bottom = height;
                if (before != null) Changed(before, now, width, height, out left, out top, out right, out bottom);
                writer.Write(new byte[] { 0x21, 0xF9, 4, 4 });
                writer.Write((ushort)hundredths);
                writer.Write(new byte[] { 0, 0, 0x2C });
                writer.Write((ushort)left);
                writer.Write((ushort)top);
                writer.Write((ushort)(right - left));
                writer.Write((ushort)(bottom - top));
                writer.Write((byte)0);
                var part = new byte[(right - left) * (bottom - top)];
                for (var y = top; y < bottom; y++) Buffer.BlockCopy(now, y * width + left, part, (y - top) * (right - left), right - left);
                Compress(part, writer);
                before = now;
            }
            writer.Write((byte)0x3B);
            return output.ToArray();
        }

        static void Changed(byte[] before, byte[] now, int width, int height, out int left, out int top, out int right, out int bottom)
        {
            left = width;
            top = height;
            right = bottom = 0;
            for (var i = 0; i < now.Length; i++)
            {
                if (before[i] == now[i]) continue;
                int x = i % width, y = i / width;
                left = Math.Min(left, x);
                right = Math.Max(right, x + 1);
                top = Math.Min(top, y);
                bottom = Math.Max(bottom, y + 1);
            }
            if (right > 0) return;
            left = top = 0;
            right = bottom = 1;
        }

        static int[] Palette(IList<byte[]> frames)
        {
            var counts = new int[1 << 18];
            foreach (var pixels in frames)
                for (var p = 0; p < pixels.Length; p += 4) counts[Key(pixels[p + 2], pixels[p + 1], pixels[p])]++;
            var boxes = new List<Box> { Measure(Enumerable.Range(0, counts.Length).Where(k => counts[k] > 0).ToList(), counts) };
            while (boxes.Count < Colors)
            {
                var widest = boxes.Where(b => b.Width > 0).OrderByDescending(b => Math.Sqrt(b.Weight) * b.Width).FirstOrDefault();
                if (widest == null) break;
                boxes.Remove(widest);
                var shift = widest.Axis;
                var sorted = widest.Keys.OrderBy(k => k >> shift & 63).ToList();
                long seen = 0;
                var cut = 1;
                for (; cut < sorted.Count - 1; cut++) if ((seen += counts[sorted[cut - 1]]) >= widest.Weight / 2) break;
                boxes.Add(Measure(sorted.Take(cut).ToList(), counts));
                boxes.Add(Measure(sorted.Skip(cut).ToList(), counts));
            }
            var palette = new int[Colors];
            for (var i = 0; i < boxes.Count; i++)
            {
                double r = 0, g = 0, b = 0;
                foreach (var k in boxes[i].Keys)
                {
                    r += (double)counts[k] * (k >> 12 & 63);
                    g += (double)counts[k] * (k >> 6 & 63);
                    b += (double)counts[k] * (k & 63);
                }
                var scale = 255.0 / 63 / boxes[i].Weight;
                palette[i] = (int)Math.Round(r * scale) << 16 | (int)Math.Round(g * scale) << 8 | (int)Math.Round(b * scale);
            }
            return palette;
        }

        static Box Measure(List<int> keys, int[] counts)
        {
            var box = new Box { Keys = keys };
            foreach (var k in keys) box.Weight += counts[k];
            foreach (var shift in new[] { 12, 6, 0 })
            {
                var width = keys.Max(k => k >> shift & 63) - keys.Min(k => k >> shift & 63);
                if (width <= box.Width) continue;
                box.Width = width;
                box.Axis = shift;
            }
            return box;
        }

        static int Key(int r, int g, int b) { return r >> 2 << 12 | g >> 2 << 6 | b >> 2; }

        // Une trame fixe : une diffusion d'erreur ferait scintiller le fond d'une image à l'autre.
        static byte[] Indexes(byte[] pixels, int width, int height, int[] palette, int[] nearest)
        {
            var indexes = new byte[width * height];
            for (var i = 0; i < indexes.Length; i++)
            {
                var nudge = (Bayer[(i / width & 3) * 4 + (i % width & 3)] * 2 - 15) * Spread / 32;
                int r = Clamp(pixels[i * 4 + 2] + nudge), g = Clamp(pixels[i * 4 + 1] + nudge), b = Clamp(pixels[i * 4] + nudge);
                var key = Key(r, g, b);
                if (nearest[key] == 0) nearest[key] = Nearest(r, g, b, palette) + 1;
                indexes[i] = (byte)(nearest[key] - 1);
            }
            return indexes;
        }

        static int Clamp(int value) { return value < 0 ? 0 : value > 255 ? 255 : value; }

        static int Nearest(int r, int g, int b, int[] palette)
        {
            int best = 0, least = int.MaxValue;
            for (var i = 0; i < palette.Length; i++)
            {
                int dr = r - (palette[i] >> 16), dg = g - (palette[i] >> 8 & 255), db = b - (palette[i] & 255);
                var distance = 3 * dr * dr + 4 * dg * dg + 2 * db * db;
                if (distance >= least) continue;
                least = distance;
                best = i;
            }
            return best;
        }

        static void Compress(byte[] data, BinaryWriter writer)
        {
            const int clear = 256, end = 257, full = 4096;
            writer.Write((byte)8);
            var block = new List<byte>(255);
            int bits = 0, held = 0, size = 9, next = end + 1;
            var known = new Dictionary<int, int>();
            Action<int> emit = code =>
            {
                bits |= code << held;
                held += size;
                for (; held >= 8; held -= 8, bits >>= 8)
                {
                    block.Add((byte)bits);
                    if (block.Count < 255) continue;
                    writer.Write((byte)255);
                    writer.Write(block.ToArray());
                    block.Clear();
                }
            };
            emit(clear);
            int current = data[0];
            for (var i = 1; i < data.Length; i++)
            {
                int longer, pair = current << 8 | data[i];
                if (known.TryGetValue(pair, out longer)) { current = longer; continue; }
                emit(current);
                if (next < full)
                {
                    known[pair] = next;
                    if (next++ == 1 << size) size++;
                }
                else
                {
                    emit(clear);
                    known.Clear();
                    size = 9;
                    next = end + 1;
                }
                current = data[i];
            }
            emit(current);
            emit(end);
            if (held > 0) block.Add((byte)bits);
            if (block.Count > 0)
            {
                writer.Write((byte)block.Count);
                writer.Write(block.ToArray());
            }
            writer.Write((byte)0);
        }
    }
}
