using System;
using System.Collections.Generic;
using System.Text.Json;

namespace Klaybou;

public enum SharedKind { Image, Code, File }

public class Shared
{
    public SharedKind Kind;
    public string Title = "", Path, Code;
    public IImage Picture;
    public readonly string Id = Guid.NewGuid().ToString("N");
}

public static partial class Json
{
    static Dictionary<string, object> Decode(string text)
    {
        try
        {
            using var document = JsonDocument.Parse(text);
            return (Dictionary<string, object>)Plain(document.RootElement);
        }
        catch (Exception e) when (e is JsonException or InvalidCastException) { throw new ArgumentException(e.Message); }
    }

    static object Plain(JsonElement value)
    {
        switch (value.ValueKind)
        {
            case JsonValueKind.Object:
                var fields = new Dictionary<string, object>();
                foreach (var field in value.EnumerateObject()) fields[field.Name] = Plain(field.Value);
                return fields;
            case JsonValueKind.Array:
                var items = new List<object>();
                foreach (var item in value.EnumerateArray()) items.Add(Plain(item));
                return items;
            case JsonValueKind.String: return value.GetString();
            case JsonValueKind.Number: return value.TryGetInt64(out var whole) ? whole : value.GetDouble();
            case JsonValueKind.True: return true;
            case JsonValueKind.False: return false;
            default: return null;
        }
    }
}
