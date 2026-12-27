using System;
using System.Threading;

namespace Klaybou
{
    public class Message
    {
        public static string Hint { get { return Say.It("Entrée pour envoyer"); } }

        public readonly Session Session;
        public readonly IntPtr Before;
        public volatile string Status = Hint;
        public volatile bool Busy, Sent;
        public DateTime SentAt;

        public Message(Session session, IntPtr before) { Session = session; Before = before; }

        public void Send(string text)
        {
            if (Busy || Sent || text.Trim() == "") return;
            Busy = true;
            Status = Say.It("J'envoie…");
            SentAt = DateTime.UtcNow;
            var thread = new Thread(() =>
            {
                string problem;
                try
                {
                    using (var app = ClaudeApp.Connect(VoiceCall.Log, Before)) problem = app == null ? Say.It("L'app Claude n'est pas ouverte.") : app.SendMessage(Session, text.Trim());
                }
                catch (Exception e)
                {
                    VoiceCall.Log("message error " + e.GetType().Name + " " + e.Message);
                    problem = Say.It("Le message n'est pas parti. Réessaie.");
                }
                VoiceCall.Log(problem ?? "message sent");
                Status = problem ?? Say.It("Envoyé");
                Sent = problem == null;
                Busy = false;
            }) { IsBackground = true };
            thread.SetApartmentState(ApartmentState.MTA);
            thread.Start();
        }
    }
}
