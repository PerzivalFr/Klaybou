using System.Collections;
using System.Collections.Generic;
using System.Linq;

namespace Klaybou
{
    public class Question
    {
        public string Text = "";
        public bool Several;
        public List<KeyValuePair<string, string>> Options = new List<KeyValuePair<string, string>>();

        public static List<Question> Read(Dictionary<string, object> input)
        {
            object list;
            input.TryGetValue("questions", out list);
            var questions = new List<Question>();
            if (list is string || !(list is IEnumerable)) return questions;
            foreach (var asked in ((IEnumerable)list).OfType<Dictionary<string, object>>())
            {
                object options;
                asked.TryGetValue("options", out options);
                var question = new Question { Text = Json.Text(asked, "question"), Several = Json.Text(asked, "multiSelect").ToLowerInvariant() == "true" };
                if (!(options is string) && options is IEnumerable)
                    foreach (var option in ((IEnumerable)options).OfType<Dictionary<string, object>>()) question.Options.Add(new KeyValuePair<string, string>(Json.Text(option, "label"), Json.Text(option, "description")));
                if (question.Text == "" || question.Options.Count == 0) return new List<Question>();
                questions.Add(question);
            }
            return questions;
        }
    }

    public class Ask
    {
        public readonly Session Session;
        public readonly List<Question> Questions;
        public readonly List<int[]> Answers = new List<int[]>();
        public readonly HashSet<int> Picked = new HashSet<int>();
        public volatile string Status = "";
        public volatile bool Busy, Sent;

        public Ask(Session session)
        {
            Session = session;
            Questions = session.Questions;
        }

        public string Id { get { return Session.AskId; } }

        public bool Complete { get { return Answers.Count >= Questions.Count; } }

        public Question Current { get { return Questions[System.Math.Min(Answers.Count, Questions.Count - 1)]; } }

        public string Key { get { return Id + "|" + Answers.Count + "|" + string.Join(",", Picked.OrderBy(i => i)) + "|" + Busy + Status; } }

        public void Pick(int option)
        {
            if (Busy || Complete) return;
            if (Current.Several)
            {
                if (!Picked.Remove(option)) Picked.Add(option);
            }
            else Give(option);
        }

        public void Confirm()
        {
            if (!Busy && !Complete && Picked.Count > 0) Give(Picked.OrderBy(i => i).ToArray());
        }

        public void Skip()
        {
            if (!Busy && !Complete) Give();
        }

        public void Back()
        {
            if (Busy || Answers.Count == 0) return;
            Status = "";
            Answers.RemoveAt(Answers.Count - 1);
            Picked.Clear();
        }

        void Give(params int[] options)
        {
            Answers.Add(options);
            Picked.Clear();
        }
    }
}
