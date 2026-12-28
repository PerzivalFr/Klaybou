using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using Tmds.DBus.Protocol;

namespace Klaybou;

// L'app Claude n'a pas d'API : on lit et on presse ses boutons par l'accessibilité de Linux, comme un lecteur d'écran.
public sealed class ClaudeApp : IDisposable
{
    readonly record struct Node(string Bus, string Path);

    const string Accessible = "org.a11y.atspi.Accessible", Card = "epitaxy-approval-card";
    const int Button = 43, Link = 88, Document = 95, Static = 116, Enabled = 8, Checked = 4, Pressed = 20;
    static readonly int[] Toggles = { 7, 44, 62 };
    static readonly TimeSpan Patience = TimeSpan.FromSeconds(3);

    readonly DBusConnection bus;
    readonly List<Node> windows;

    ClaudeApp(DBusConnection bus, List<Node> windows)
    {
        this.bus = bus;
        this.windows = windows;
    }

    public void Dispose() => bus.Dispose();

    // Null si Claude n'a pas été lancé avec l'accessibilité.
    public static async Task<ClaudeApp> Connect()
    {
        string address;
        using (var session = new DBusConnection(DBusAddress.Session))
        {
            await session.ConnectAsync();
            address = await session.CallMethodAsync(Message(session, new Node("org.a11y.Bus", "/org/a11y/bus"), "org.a11y.Bus", "GetAddress"), (Message m, object _) => m.GetBodyReader().ReadString(), null).WaitAsync(Patience);
        }
        var bus = new DBusConnection(address);
        try
        {
            await bus.ConnectAsync();
            var windows = new List<Node>();
            foreach (var app in await Children(bus, new Node("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root")))
                if (await IsClaude(bus, app)) windows.AddRange(await Children(bus, app));
            var claude = new ClaudeApp(bus, windows);
            foreach (var window in windows) if ((await claude.All(window, Button)).Count > 0) return claude;
        }
        catch
        {
            bus.Dispose();
            throw;
        }
        bus.Dispose();
        return null;
    }

    static async Task<bool> IsClaude(DBusConnection bus, Node app)
    {
        try
        {
            var pid = await bus.CallMethodAsync(Message(bus, new Node("org.freedesktop.DBus", "/org/freedesktop/DBus"), "org.freedesktop.DBus", "GetConnectionUnixProcessID", "s", (ref MessageWriter w) => w.WriteString(app.Bus)), (Message m, object _) => m.GetBodyReader().ReadUInt32(), null).WaitAsync(Patience);
            using var process = Process.GetProcessById((int)pid);
            return process.ProcessName == "claude-desktop";
        }
        catch (Exception e) when (e is DBusErrorReplyException or ArgumentException or InvalidOperationException) { return false; }
    }

    public async Task<string> Decide(Permit permit, bool allow)
    {
        if (!await Navigate(permit.Session)) return Say.It("L'app Claude n'a pas affiché cette session.");
        Node? button = null;
        if (!await Until(5000, async () => (button = await Choice(permit, allow)) != null)) return Say.It("L'app Claude ne montre pas cette demande. Ouvre la session pour répondre.");
        for (var attempt = 1; attempt <= 3; attempt++)
        {
            // La carte a pu changer depuis que la demande a été lue.
            if (!permit.Request.StillAsked()) return attempt > 1 ? null : Say.It("L'app Claude ne montre pas cette demande. Ouvre la session pour répondre.");
            var pressed = button.Value;
            await Press(pressed);
            if (await Until(1800, async () => (button = await Choice(permit, allow)) == null)) return null;
            // Un autre bouton veut dire une autre demande, que personne n'a encore lue.
            if (button != pressed) return null;
        }
        return Say.It("Ta réponse n'est pas partie. Réessaie ou ouvre la session.");
    }

    public async Task<string> Answer(Ask ask)
    {
        if (!await Navigate(ask.Session)) return Say.It("L'app Claude n'a pas affiché cette session.");
        for (var i = 0; i < ask.Questions.Count; i++)
        {
            // Après un premier essai coupé en route, l'app peut déjà être à une question suivante.
            var shown = -1;
            var first = i;
            if (!await Until(5000, async () =>
            {
                for (var k = first; k < ask.Questions.Count; k++) if (await Rows(ask.Session, ask.Questions[k]) != null) { shown = k; return true; }
                return false;
            })) return Say.It("La question n'est plus affichée dans l'app Claude.");
            i = shown;
            if (ask.Answers[i].Length == 0 ? await Skip(ask.Session, ask.Questions[i]) : await Give(ask.Session, ask.Questions[i], ask.Answers[i])) continue;
            return Say.It(ask.Answers[i].Length == 0 ? "La question n'a pas été passée. Réessaie ou ouvre la session." : "Ta réponse n'est pas partie. Réessaie ou ouvre la session.");
        }
        return null;
    }

    async Task<bool> Give(Session session, Question question, int[] answer)
    {
        var idle = await Corner(session, question) is { } before ? await Name(before) + await IsEnabled(before) : "";
        var begun = false;
        for (var k = 0; k < question.Options.Count; k++)
        {
            var rank = k;
            if (await Rows(session, question) is not { } rows) break;
            var on = await IsOn(rows[k]);
            begun |= on;
            if (on == answer.Contains(k)) continue;
            await Press(rows[k]);
            await Until(1500, async () => await Rows(session, question) is not { } now || await IsOn(now[rank]) == answer.Contains(rank));
        }
        if (await Gone(session, question, 1200)) return true;
        // Tant que rien n'est choisi, le bouton du coin est grisé ou dit « Passer ».
        Node? next = null;
        if (await Until(2500, async () =>
        {
            next = await Corner(session, question);
            if (next is not { } corner || !await IsEnabled(corner)) return false;
            var name = await Name(corner);
            return !Labels.Skip.Contains(name) && (begun || name + true != idle);
        })) await Press(next.Value);
        return await Gone(session, question, 4000);
    }

    async Task<bool> Skip(Session session, Question question)
    {
        Node? skip = null;
        if (!await Until(1200, async () => (skip = await InFooter(session, question, Labels.Skip)) != null)) return false;
        await Press(skip.Value);
        if (await Gone(session, question, 1200)) return true;
        // À la dernière question d'une série, l'app note « passée » puis attend « Tout envoyer ».
        Node? send = null;
        if (await Until(2500, async () => (send = await Corner(session, question)) is { } corner && await IsEnabled(corner) && Array.IndexOf(Labels.Skip, await Name(corner)) < 0)) await Press(send.Value);
        return await Gone(session, question, 4000);
    }

    // Pendant que l'app redessine sa carte, les propositions disparaissent un instant.
    Task<bool> Gone(Session session, Question question, int milliseconds) => Until(milliseconds, async () =>
    {
        if (await Showing(session) == null || await Rows(session, question) != null) return false;
        await Task.Delay(250);
        return await Showing(session) != null && await Rows(session, question) == null;
    });

    async Task<List<Node>> Rows(Session session, Question question)
    {
        if (await Showing(session) is not { } window) return null;
        var toggles = new List<(Node Node, string Name)>();
        foreach (var toggle in await All(window, Toggles)) toggles.Add((toggle, Bare(await Name(toggle))));
        var rows = new List<Node>();
        foreach (var option in question.Options)
        {
            var found = toggles.FindLastIndex(t => t.Name == Bare(option.Key + option.Value) || option.Value == "" && t.Name == Bare(option.Key));
            if (found < 0) return null;
            rows.Add(toggles[found].Node);
        }
        return rows;
    }

    async Task<List<(Node Node, Rect Area)>> Footer(Session session, Question question)
    {
        var found = new List<(Node, Rect)>();
        if (await Showing(session) is not { } window || await Rows(session, question) is not { } rows) return found;
        var last = await Area(rows[^1]);
        foreach (var button in await All(window, Button))
        {
            var area = await Area(button);
            if (area.Top >= last.Bottom - 2 && area.Top < last.Bottom + 140 && area.Left > last.Left - 5 && area.Right < last.Right + 20) found.Add((button, area));
        }
        return found;
    }

    async Task<Node?> Corner(Session session, Question question)
    {
        var buttons = await Footer(session, question);
        return buttons.Count == 0 ? null : buttons.MaxBy(b => b.Area.Bottom + b.Area.Right).Node;
    }

    async Task<Node?> InFooter(Session session, Question question, string[] names)
    {
        foreach (var (button, _) in await Footer(session, question)) if (Array.IndexOf(names, await Name(button)) >= 0 && await IsEnabled(button)) return button;
        return null;
    }

    async Task<Node?> Choice(Permit permit, bool allow)
    {
        if (await Showing(permit.Session) is not { } window) return null;
        foreach (var deny in await Named(await All(window, Button), Labels.Deny))
        {
            if (await CardOf(deny) is not { } card) continue;
            if (!await Proves(card, permit.Request)) continue;
            var others = false;
            if (!permit.Request.Whole) foreach (var other in permit.Request.Rivals) others |= other.Whole && other.Proofs.Count > 0 && await Proves(card, other);
            if (others) continue;
            if (!allow) return deny;
            var buttons = await All(card, Button);
            foreach (var once in (await Named(buttons, Labels.AllowOnce)).Concat(await Named(buttons, Labels.Allow, true))) if (await IsEnabled(once)) return once;
        }
        return null;
    }

    async Task<bool> Proves(Node card, Request request)
    {
        foreach (var proof in request.Proofs) if (!(request.Whole ? await Shows(card, proof) : Request.Names(await Words(card), proof))) return false;
        return true;
    }

    async Task<Node?> CardOf(Node node)
    {
        for (var up = 0; up < 20; up++)
        {
            if ((await Attributes(node)).GetValueOrDefault("class", "").Contains(Card)) return node;
            node = await Parent(node);
            if (node.Path.EndsWith("/null", StringComparison.Ordinal)) return null;
        }
        return null;
    }

    async Task<bool> Navigate(Session session)
    {
        if (await Showing(session) != null) return true;
        foreach (var link in await Links(session))
        {
            await Press(link);
            if (await Until(3000, async () => await Showing(session) != null)) return true;
        }
        Ui.Open(session.Page);
        return await Until(6000, async () => await Showing(session) != null);
    }

    // Sous Linux, une session de la barre latérale n'a pas d'adresse, seulement son nom suivi de son état : « Site vitrine En cours ».
    async Task<List<Node>> Links(Session session)
    {
        var found = new List<(Node Node, bool Sure, int Length)>();
        foreach (var window in windows)
            foreach (var link in await All(window, Link))
            {
                var name = await Name(link);
                var sure = (await Address(link)).Contains(Id(session));
                if (sure || name == session.Name || name.StartsWith(session.Name + " ", StringComparison.Ordinal)) found.Add((link, sure, name.Length));
            }
        return found.OrderBy(l => l.Sure ? 0 : 1).ThenBy(l => l.Length).Take(3).Select(l => l.Node).ToList();
    }

    // La page de la session, et rien d'autre : la fenêtre peut aussi montrer des sites web. Le titre ne sert que si aucune page ne dit sa session.
    async Task<Node?> Showing(Session session)
    {
        var told = false;
        foreach (var window in windows)
            foreach (var page in await All(window, Document))
            {
                var address = await Location(page);
                if (address.Contains(Id(session))) return page;
                told |= Regex.IsMatch(address, "/(local|session|cse)_");
            }
        if (told || session.Link == null) return null;
        foreach (var window in windows) if (Regex.IsMatch(await Name(window), "^" + Regex.Escape(session.Name) + " [—–-] ")) return window;
        return null;
    }

    // Le même identifiant s'écrit session_ ou cse_ selon les écrans.
    static string Id(Session session) => session.Page[(session.Page.LastIndexOf('_') + 1)..];

    // Le raccourci clavier peut suivre le nom : « Refuser Échap ».
    async Task<List<Node>> Named(List<Node> nodes, string[] names, bool exactly = false)
    {
        var found = new List<Node>();
        foreach (var node in nodes)
        {
            var name = await Name(node);
            if (names.Any(n => name == n || !exactly && name.StartsWith(n + " ", StringComparison.Ordinal))) found.Add(node);
        }
        return found;
    }

    // Un élément doit montrer la commande exacte : « npm test » ne prouve rien si la carte dit « npm test && rm -rf . ».
    // La commande est dans un élément « code ». Le reste de la carte ne prouve rien : la description pourrait citer une autre commande.
    async Task<bool> Shows(Node card, string proof)
    {
        var codes = await Codes(card);
        foreach (var code in codes) if (!Request.Same(string.Concat(await Words(code)), proof)) return false;
        return codes.Count > 0 || proof.StartsWith("http", StringComparison.Ordinal) && await Repeats(card, proof);
    }

    async Task<List<Node>> Codes(Node node)
    {
        var found = new List<Node>();
        foreach (var child in await Children(bus, node))
            if ((await Attributes(child)).GetValueOrDefault("tag", "") == "code") found.Add(child);
            else found.AddRange(await Codes(child));
        return found;
    }

    async Task<bool> Repeats(Node node, string proof)
    {
        var text = string.Concat(await Words(node));
        if (Request.Same(text, proof)) return true;
        if (!Request.May(text, proof)) return false;
        foreach (var child in await Children(bus, node)) if (await Repeats(child, proof)) return true;
        return false;
    }

    async Task<List<string>> Words(Node node)
    {
        var words = new List<string>();
        foreach (var part in await All(node, Static)) words.Add(await Name(part));
        return words;
    }

    // La question vient de la transcription, en Markdown ; l'app l'affiche mise en forme.
    static string Bare(string text) => Regex.Replace(text, @"[\s*_`]+", "");

    static async Task<bool> Until(int milliseconds, Func<Task<bool>> ready)
    {
        var watch = Stopwatch.StartNew();
        do
        {
            // La page se redessine : un élément peut disparaître entre deux questions.
            try { if (await ready()) return true; }
            catch (DBusErrorReplyException) { }
            await Task.Delay(60);
        }
        while (watch.ElapsedMilliseconds < milliseconds);
        return false;
    }

    delegate void Fill(ref MessageWriter writer);

    static MessageBuffer Message(DBusConnection bus, Node to, string on, string method, string signature = null, Fill fill = null)
    {
        var writer = bus.GetMessageWriter();
        try
        {
            writer.WriteMethodCallHeader(to.Bus, to.Path, on, method, signature);
            fill?.Invoke(ref writer);
            return writer.CreateMessage();
        }
        finally { writer.Dispose(); }
    }

    static Task<T> Call<T>(DBusConnection bus, Node to, string on, string method, MessageValueReader<T> read, string signature = null, Fill fill = null) => bus.CallMethodAsync(Message(bus, to, on, method, signature, fill), read, null).WaitAsync(Patience);

    static Task<VariantValue> Property(DBusConnection bus, Node of, string name) => Call(bus, of, "org.freedesktop.DBus.Properties", "Get", (Message m, object _) => m.GetBodyReader().ReadVariantValue(), "ss", (ref MessageWriter w) =>
    {
        w.WriteString(Accessible);
        w.WriteString(name);
    });

    static List<Node> Nodes(Message message, object _)
    {
        var found = new List<Node>();
        var reader = message.GetBodyReader();
        var end = reader.ReadArrayStart(DBusType.Struct);
        while (reader.HasNext(end))
        {
            reader.AlignStruct();
            found.Add(new Node(reader.ReadString(), reader.ReadObjectPathAsString()));
        }
        return found;
    }

    static Task<List<Node>> Children(DBusConnection bus, Node of) => Call(bus, of, Accessible, "GetChildren", Nodes);

    async Task<string> Name(Node node) => (await Property(bus, node, "Name")).GetString();

    async Task<Node> Parent(Node node)
    {
        var parent = await Property(bus, node, "Parent");
        return new Node(parent.GetItem(0).GetString(), parent.GetItem(1).GetObjectPathAsString());
    }

    Task<Dictionary<string, string>> Attributes(Node node) => Call(bus, node, Accessible, "GetAttributes", (Message m, object _) =>
    {
        var found = new Dictionary<string, string>();
        var reader = m.GetBodyReader();
        var end = reader.ReadDictionaryStart();
        while (reader.HasNext(end))
        {
            reader.AlignStruct();
            found[reader.ReadString()] = reader.ReadString();
        }
        return found;
    });

    Task<uint[]> State(Node node) => Call(bus, node, Accessible, "GetState", (Message m, object _) => m.GetBodyReader().ReadArrayOfUInt32());

    async Task<bool> IsEnabled(Node node) => ((await State(node))[0] & 1u << Enabled) != 0;

    async Task<bool> IsOn(Node node) => ((await State(node))[0] & (1u << Checked | 1u << Pressed)) != 0;

    async Task<Rect> Area(Node node) => await Call(bus, node, "org.a11y.atspi.Component", "GetExtents", (Message m, object _) =>
    {
        var reader = m.GetBodyReader();
        reader.AlignStruct();
        return new Rect(reader.ReadInt32(), reader.ReadInt32(), reader.ReadInt32(), reader.ReadInt32());
    }, "u", (ref MessageWriter w) => w.WriteUInt32(1));

    Task<string> Address(Node link) => Call(bus, link, "org.a11y.atspi.Hyperlink", "GetURI", (Message m, object _) => m.GetBodyReader().ReadString(), "i", (ref MessageWriter w) => w.WriteInt32(0));

    Task<string> Location(Node page) => Call(bus, page, "org.a11y.atspi.Document", "GetAttributeValue", (Message m, object _) => m.GetBodyReader().ReadString(), "s", (ref MessageWriter w) => w.WriteString("URI"));

    Task<bool> Press(Node node) => Call(bus, node, "org.a11y.atspi.Action", "DoAction", (Message m, object _) => m.GetBodyReader().ReadBool(), "i", (ref MessageWriter w) => w.WriteInt32(0));

    // Une seule question pour toute la page : la parcourir élément par élément prendrait des secondes.
    Task<List<Node>> All(Node inside, params int[] wanted) => Call(bus, inside, "org.a11y.atspi.Collection", "GetMatches", Nodes, "(aiia{ss}iaiiasib)uib", (ref MessageWriter w) =>
    {
        const int matchAll = 1, matchAny = 2, inOrder = 1;
        var roles = new int[4];
        foreach (var role in wanted) roles[role / 32] |= 1 << role % 32;
        w.WriteStructureStart();
        w.WriteArray(new[] { 0, 0 });
        w.WriteInt32(matchAll);
        w.WriteDictionaryEnd(w.WriteDictionaryStart());
        w.WriteInt32(matchAll);
        w.WriteArray(roles);
        w.WriteInt32(matchAny);
        w.WriteArray(Array.Empty<string>());
        w.WriteInt32(matchAll);
        w.WriteBool(false);
        w.WriteUInt32(inOrder);
        w.WriteInt32(0);
        w.WriteBool(true);
    });
}
