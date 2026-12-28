using System;
using System.IO;
using System.Net.Sockets;
using System.Threading.Tasks;
using Tmds.DBus.Protocol;

namespace Klaybou;

public static class Answer
{
    public static void Decide(Permit permit, bool allow)
    {
        if (permit.Busy || permit.Sent || !permit.Request.Complete) return;
        permit.Busy = true;
        permit.Status = Say.It("J'envoie ta réponse…");
        Tell(permit.Session, app => app.Decide(permit, allow), problem =>
        {
            permit.Status = problem ?? "";
            permit.Sent = problem == null;
            permit.Busy = false;
        });
    }

    public static void Send(Ask ask)
    {
        if (ask.Busy || ask.Sent || !ask.Complete) return;
        ask.Busy = true;
        ask.Status = Say.It("J'envoie ta réponse…");
        Tell(ask.Session, app => app.Answer(ask), problem =>
        {
            ask.Status = problem ?? "";
            ask.Sent = problem == null;
            ask.Busy = false;
        });
    }

    static void Tell(Session session, Func<ClaudeApp, Task<string>> act, Action<string> done)
    {
        Task.Run(async () =>
        {
            string problem;
            try
            {
                using var app = await ClaudeApp.Connect();
                if (app == null) Ui.Open(session.Page);
                problem = app == null ? Say.It("J'ouvre la session : réponds-y. Pour répondre d'ici, quitte l'app Claude et relance-la avec l'accessibilité (voir le README).") : await act(app);
            }
            catch (Exception e) when (e is DBusExceptionBase or TimeoutException or IOException or SocketException or InvalidOperationException) { problem = Say.It("Ta réponse n'est pas partie. Réessaie ou ouvre la session."); }
            done(problem);
        });
    }
}
