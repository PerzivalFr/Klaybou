using System;
using System.Threading;

namespace Klaybou
{
    public static class Answer
    {
        public static void Send(Ask ask)
        {
            if (ask.Busy || ask.Sent || !ask.Complete) return;
            ask.Busy = true;
            ask.Status = Say.It("J'envoie ta réponse…");
            Tell(app => app.Answer(ask), problem =>
            {
                ask.Status = problem ?? "";
                ask.Sent = problem == null;
                ask.Busy = false;
            });
        }

        public static void Decide(Permit permit, bool allow)
        {
            if (permit.Busy || permit.Sent || !permit.Request.Complete) return;
            permit.Busy = true;
            permit.Status = Say.It("J'envoie ta réponse…");
            Tell(app => app.Decide(permit, allow), problem =>
            {
                permit.Status = problem ?? "";
                permit.Sent = problem == null;
                permit.Busy = false;
            });
        }

        static void Tell(Func<ClaudeApp, string> act, Action<string> done)
        {
            var before = Win.GetForegroundWindow();
            var thread = new Thread(() =>
            {
                string problem;
                try
                {
                    using (var app = ClaudeApp.Connect(VoiceCall.Log, before)) problem = app == null ? Say.It("L'app Claude n'est pas ouverte.") : act(app);
                }
                catch (Exception e)
                {
                    VoiceCall.Log("answer error " + e.GetType().Name + " " + e.Message);
                    problem = Say.It("Ta réponse n'est pas partie. Réessaie ou ouvre la session.");
                }
                VoiceCall.Log(problem ?? "answer sent");
                done(problem);
            }) { IsBackground = true };
            thread.SetApartmentState(ApartmentState.MTA);
            thread.Start();
        }
    }
}
