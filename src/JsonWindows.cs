using System.Collections.Generic;
using System.Web.Script.Serialization;

namespace Klaybou
{
    public static partial class Json
    {
        static Dictionary<string, object> Decode(string s) { return new JavaScriptSerializer { MaxJsonLength = int.MaxValue }.Deserialize<Dictionary<string, object>>(s); }
    }
}
