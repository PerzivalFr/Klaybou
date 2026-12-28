using System;
using System.IO;
using System.Media;

namespace Klaybou
{
    public static class Bell
    {
        const int Rate = 22050;
        static readonly TimeSpan Every = TimeSpan.FromSeconds(6);

        static SoundPlayer player;
        static DateTime rung;

        public static void Ring()
        {
            if (DateTime.UtcNow - rung < Every) return;
            rung = DateTime.UtcNow;
            if (player == null) player = new SoundPlayer(Wave());
            player.Stream.Position = 0;
            player.Play();
        }

        public static void Hush()
        {
            if (player != null && rung != DateTime.MinValue) player.Stop();
            rung = DateTime.MinValue;
        }

        // Deux notes douces, jouées deux fois.
        public static MemoryStream Wave()
        {
            var notes = new[] { Tuple.Create(0.0, 659.3), Tuple.Create(0.16, 987.8), Tuple.Create(0.62, 659.3), Tuple.Create(0.78, 987.8) };
            var count = (int)(Rate * 1.7);
            var stream = new MemoryStream();
            var writer = new BinaryWriter(stream);
            writer.Write("RIFF".ToCharArray()); writer.Write(36 + count * 2); writer.Write("WAVEfmt ".ToCharArray());
            writer.Write(16); writer.Write((short)1); writer.Write((short)1); writer.Write(Rate); writer.Write(Rate * 2); writer.Write((short)2); writer.Write((short)16);
            writer.Write("data".ToCharArray()); writer.Write(count * 2);
            for (var i = 0; i < count; i++)
            {
                double t = (double)i / Rate, level = 0;
                foreach (var note in notes)
                {
                    var since = t - note.Item1;
                    if (since > 0) level += Math.Min(1, since * 90) * Math.Exp(-since * 6.5) * (Math.Sin(2 * Math.PI * note.Item2 * since) + 0.25 * Math.Sin(4 * Math.PI * note.Item2 * since));
                }
                writer.Write((short)(level * 5200));
            }
            stream.Position = 0;
            return stream;
        }
    }
}
