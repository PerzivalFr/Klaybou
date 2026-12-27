using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;

namespace Klaybou
{
    public static class Sprites
    {
        const double ClayLight = 0.62;

        const int MostFrames = 420, FittingFrame = 6;

        static readonly object gate = new object();
        static readonly Dictionary<string, ImageSource[]> cache = new Dictionary<string, ImageSource[]>();
        static readonly List<string> recent = new List<string>();
        static readonly HashSet<string> loading = new HashSet<string>();
        static int look;

        static volatile Dictionary<string, ImageSource> fittings = new Dictionary<string, ImageSource>();
        static volatile string fittedColor = "";
        static int fitting;
        static Dictionary<string, Sheet> cutouts;

        static string posed;
        static ImageSource still;

        public static bool Busy { get { lock (gate) return loading.Count > 0; } }

        public static void Clear()
        {
            lock (gate)
            {
                look++;
                cache.Clear();
                recent.Clear();
                loading.Clear();
            }
            posed = null;
        }

        public static ImageSource Still(string level)
        {
            if (posed == level) return still;
            still = Settings.Flat ? Flat.Frames(level)[0] : Load(level + ".big")[0];
            posed = level;
            return still;
        }

        // Rend null tant que l'animation se prépare : rien ne doit bloquer le fil de l'affichage.
        public static ImageSource[] Ready(string name)
        {
            lock (gate)
            {
                ImageSource[] frames;
                recent.Remove(name);
                recent.Add(name);
                if (cache.TryGetValue(name, out frames)) return frames;
                if (Settings.Flat) return Keep(name, Flat.Frames(name));
                if (!loading.Add(name)) return null;
                var asked = look;
                ThreadPool.QueueUserWorkItem(_ => Prepare(name, asked));
                return null;
            }
        }

        static void Prepare(string name, int asked)
        {
            lock (gate) if (asked != look) return;
            var frames = name == "bedtime" ? Load("wake").Reverse().ToArray() : Load(name);
            lock (gate)
            {
                if (asked != look) return;
                loading.Remove(name);
                Keep(name, frames);
            }
        }

        static ImageSource[] Keep(string name, ImageSource[] frames)
        {
            while (recent.Count > 1 && recent[0] != name && cache.Values.Sum(c => c.Length) > MostFrames)
            {
                cache.Remove(recent[0]);
                recent.RemoveAt(0);
            }
            return cache[name] = frames;
        }

        public static bool CanFit { get { return Settings.Flat || fittedColor == Settings.Color.Id; } }

        static IEnumerable<string> Racks { get { return new[] { Settings.Hats, Settings.Faces, Settings.Bodies, Settings.Backs, Settings.Hands }.SelectMany(r => r).Select(c => c.Id).Distinct(); } }

        // Les vignettes de l'ancienne couleur restent affichées tant que les nouvelles se préparent.
        public static void PrepareFittings()
        {
            if (CanFit || Interlocked.Exchange(ref fitting, 1) == 1) return;
            ThreadPool.QueueUserWorkItem(_ =>
            {
                if (cutouts == null)
                {
                    var cut = new Dictionary<string, Sheet> { { "", Cut(Read("work", false), 4) }, { "clay", Cut(Read("clay.work", true), 1) } };
                    foreach (var id in Racks.Where(id => id != "")) cut[id] = Cut(Read(id + ".work", false), 4);
                    cutouts = cut;
                }
                for (string color = null; color != Settings.Color.Id;)
                {
                    color = Settings.Color.Id;
                    var bare = cutouts[""];
                    var painted = (byte[])bare.Pixels.Clone();
                    if (Settings.Color != Settings.Colors[0]) Paint(painted, cutouts["clay"].Pixels, bare.Width, bare.Height);
                    var ready = new Dictionary<string, ImageSource>();
                    foreach (var worn in Racks.Select(id => new[] { id }).Concat(Settings.Outfits.Select(o => o.Ids)))
                    {
                        var pixels = (byte[])painted.Clone();
                        foreach (var id in worn.Where(id => id != "")) Cover(pixels, cutouts[id].Pixels);
                        ready[string.Join("/", worn)] = Ui.Frame(pixels, bare.Width, bare.Width * 4, 0);
                    }
                    if (color != Settings.Color.Id) continue;
                    fittings = ready;
                    fittedColor = color;
                }
                Interlocked.Exchange(ref fitting, 0);
            });
        }

        static Sheet Cut(Sheet strip, int bytes)
        {
            var size = strip.Height;
            var pixels = new byte[size * size * bytes];
            for (var y = 0; y < size; y++) Buffer.BlockCopy(strip.Pixels, (y * strip.Width + FittingFrame * size) * bytes, pixels, y * size * bytes, size * bytes);
            return new Sheet { Pixels = pixels, Width = size, Height = size };
        }

        public static ImageSource Fitting(params string[] worn)
        {
            if (Settings.Flat) return Flat.Fitting(worn);
            PrepareFittings();
            ImageSource ready;
            return fittings.TryGetValue(string.Join("/", worn), out ready) ? ready : null;
        }

        static ImageSource[] Load(string name)
        {
            var sheet = Read(name, false);
            int width = sheet.Width, size = sheet.Height;
            var pixels = sheet.Pixels;
            if (Settings.Color != Settings.Colors[0])
            {
                var clay = Read("clay." + name, true);
                if (clay != null) Paint(pixels, clay.Pixels, width, size);
            }
            foreach (var worn in Settings.Worn.Where(w => w.Id != ""))
            {
                var layer = Read(worn.Id + "." + name, false);
                if (layer != null) Cover(pixels, layer.Pixels);
            }

            var frames = new ImageSource[width / size];
            for (var i = 0; i < frames.Length; i++) frames[i] = Ui.Frame(pixels, size, width * 4, i * size * 4);
            return frames;
        }

        static Sheet Read(string name, bool mask)
        {
            using (var stream = Assembly.GetExecutingAssembly().GetManifestResourceStream(name + ".png")) return stream == null ? null : Ui.Load(stream, mask);
        }

        static void Paint(byte[] pixels, byte[] clay, int width, int size)
        {
            var plain = Settings.Color.Color;
            var hues = Settings.Rainbow ? Enumerable.Range(0, 360).Select(h => Tint.From(h, 0.78, 0.60)).ToArray() : null;
            for (int i = 0, p = 0; i < clay.Length; i++, p += 4)
            {
                if (clay[i] == 0 || pixels[p + 3] == 0) continue;
                var color = hues == null ? plain : hues[(int)(330.0 * (i % width % size + 0.35 * (i / width)) / size) % 360];
                double alpha = pixels[p + 3], amount = clay[i] / 255.0;
                var light = (0.114 * pixels[p] + 0.587 * pixels[p + 1] + 0.299 * pixels[p + 2]) / alpha / ClayLight;
                var shine = Math.Max(0, Math.Min(1, (light - 1) * 0.9));
                var shade = Math.Min(1, light);
                pixels[p] = Blend(pixels[p], color.B, shade, shine, alpha, amount);
                pixels[p + 1] = Blend(pixels[p + 1], color.G, shade, shine, alpha, amount);
                pixels[p + 2] = Blend(pixels[p + 2], color.R, shade, shine, alpha, amount);
            }
        }

        static byte Blend(byte before, byte target, double shade, double shine, double alpha, double amount)
        {
            var painted = (target * shade * (1 - shine) + 255 * shine) * alpha / 255;
            return (byte)(before + (painted - before) * amount);
        }

        static void Cover(byte[] pixels, byte[] worn)
        {
            for (var p = 0; p < pixels.Length; p += 4)
            {
                if (worn[p + 3] == 0) continue;
                var left = 255 - worn[p + 3];
                for (var c = p; c < p + 4; c++) pixels[c] = (byte)Math.Min(255, worn[c] + pixels[c] * left / 255);
            }
        }
    }

    public class Mascot : Image
    {
        string[] clips;
        int clip;
        double time;

        public Mascot(double size, params string[] clips)
        {
            Width = Height = size;
            Ui.Smooth(this);
            Play(clips);
        }

        string Current { get { return clips[clip]; } }

        public int Rate { get { return Settings.Flat ? Flat.Rate(Current) : Current == "sleep" ? 12 : Level.Has(Current) ? 30 : 24; } }

        int Shown { get { return (int)(time * Rate + 0.001); } }

        public bool Settled { get { return clip == clips.Length - 1; } }

        public void Play(params string[] next)
        {
            clips = Settings.Flat ? new[] { next[next.Length - 1] } : next;
            clip = 0;
            time = 0;
            foreach (var later in clips.Skip(1)) Sprites.Ready(later);
            Tick(0);
        }

        public void Refresh() { Tick(0); }

        public void Tick(double seconds)
        {
            if (Settings.Flat && clips.Length > 1) { Play(clips); return; }
            var frames = Sprites.Ready(clips[clip]);
            if (frames == null) return;
            time += seconds;
            while (clip < clips.Length - 1 && Shown >= frames.Length)
            {
                time -= (double)frames.Length / Rate;
                clip++;
                frames = Sprites.Ready(clips[clip]);
                if (frames == null) return;
            }
            var frame = frames[Shown % frames.Length];
            if (Source != frame) Source = frame;
        }
    }
}
