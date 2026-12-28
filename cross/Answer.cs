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
        Task.Run(async () =>
        {
            string problem;
            try
            {
                using var app = await ClaudeApp.Connect();
                if (app == null) Ui.Open(permit.Session.Page);
                problem = app == null ? Say.It("J'ouvre la session : réponds-y. Pour répondre d'ici, quitte l'app Claude et relance-la avec l'accessibilité (voir le README).") : await app.Decide(permit, allow);
            }
            catch (Exception e) when (e is DBusExceptionBase or TimeoutException or IOException or SocketException or InvalidOperationException) { problem = Say.It("Ta réponse n'est pas partie. Réessaie ou ouvre la session."); }
            permit.Status = problem ?? "";
            permit.Sent = problem == null;
            permit.Busy = false;
        });
    }
}
