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
            var before = Win.GetForegroundWindow();
            var thread = new Thread(() =>
            {
                string problem;
                try
                {
                    using (var app = ClaudeApp.Connect(VoiceCall.Log, before)) problem = app == null ? Say.It("L'app Claude n'est pas ouverte.") : app.Answer(ask);
                }
                catch (Exception e)
                {
                    VoiceCall.Log("answer error " + e.GetType().Name + " " + e.Message);
                    problem = Say.It("Ta réponse n'est pas partie. Réessaie ou ouvre la session.");
                }
                VoiceCall.Log(problem ?? "answer sent");
                ask.Status = problem ?? "";
                ask.Sent = problem == null;
                ask.Busy = false;
            }) { IsBackground = true };
            thread.SetApartmentState(ApartmentState.MTA);
            thread.Start();
        }
    }
}
