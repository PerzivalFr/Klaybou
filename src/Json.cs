using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Text;

namespace Klaybou
{
    public static partial class Json
    {
        public static Dictionary<string, object> Parse(string s)
        {
            return Decode(s);
        }

        public static string Text(Dictionary<string, object> d, string key)
        {
            object v;
            return d.TryGetValue(key, out v) && v != null ? v.ToString() : "";
        }

        public static long Number(Dictionary<string, object> d, string key)
        {
            long value;
            return long.TryParse(Text(d, key), NumberStyles.Integer, CultureInfo.InvariantCulture, out value) ? value : 0;
        }

        public static string ReadShared(string file, int tailBytes)
        {
            using (var stream = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
            {
                if (tailBytes > 0 && stream.Length > tailBytes) stream.Seek(-tailBytes, SeekOrigin.End);
                using (var reader = new StreamReader(stream, Encoding.UTF8)) return reader.ReadToEnd();
            }
        }
    }
}
