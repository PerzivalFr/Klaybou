using System;
using System.Windows;
using System.Windows.Controls;

namespace Klaybou
{
    public static class Guide
    {
        static readonly string[][] Sayings =
        {
            new[] { "« Tu en es où ? »", "Il te raconte ce qu'il a fait et ce qu'il lui reste." },
            new[] { "« Montre-moi une image du résultat »", "Elle s'ouvre en grand dans Klaybou, sans quitter ton jeu." },
            new[] { "« Montre-moi le code »", "Tu le lis sans quitter ton jeu, puis tu dis à Claude quoi en faire." },
            new[] { "« Ajoute un bouton pour partager »", "Demande ce que tu veux : il s'y met, et continue une fois l'appel fini." },
            new[] { "« L'image est bonne »", "Ça ferme l'image, et l'appel continue." },
            new[] { "« C'est bon »", "Ça raccroche. Sinon, 30 secondes de silence suffisent." }
        };

        static readonly string[][] Calls =
        {
            new[] { "\uE720", "Le micro", "Appelle une session et parle-lui." },
            new[] { "\uE70F", "Le crayon", "Écris-lui, sa réponse arrive au même endroit." }
        };

        static readonly string[][] Gestures =
        {
            new[] { "\uE76C", "Clique sur une session", "Elle s'ouvre dans l'app Claude." },
            new[] { "\uE9D2", "Le graphique", "Tes tokens, et le Klaybou qui va avec." },
            new[] { "\uE713", "L'engrenage, ou un clic droit", "Personnage, affichage, démarrage et comportement." }
        };

        public static void Fill(Panel page, Action<Panel, string, string> head)
        {
            if (Ui.Calls)
            {
                head(page, "Pendant un appel, dis par exemple", null);
                foreach (var saying in Sayings) page.Children.Add(Row(null, saying[0], saying[1]));
            }
            head(page, "Dans la liste des sessions", null);
            if (Ui.Calls) foreach (var call in Calls) page.Children.Add(Row(call[0], call[1], call[2]));
            foreach (var gesture in Gestures) page.Children.Add(Row(gesture[0], gesture[1], gesture[2]));
        }

        static UIElement Row(string glyph, string title, string detail)
        {
            var texts = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            var name = Look.Label(Say.It(title), 14, Look.Text);
            name.FontWeight = FontWeights.SemiBold;
            texts.Children.Add(name);
            var note = Look.Label(Say.It(detail), 12.5, Look.Muted);
            note.TextWrapping = TextWrapping.Wrap;
            note.Margin = new Thickness(0, 1, 0, 0);
            texts.Children.Add(note);

            var row = new DockPanel();
            if (glyph != null) row.Children.Add(new Border { Width = 32, Height = 32, CornerRadius = new CornerRadius(16), Background = Look.Glass, Margin = new Thickness(0, 0, 12, 0), VerticalAlignment = VerticalAlignment.Center, Child = Look.Icon(glyph, 13, Look.Clay) });
            row.Children.Add(texts);
            return new Border { Padding = new Thickness(14, 8, 14, 9), Margin = new Thickness(0, 0, 0, 5), CornerRadius = new CornerRadius(12), Background = Look.Glass, Child = row };
        }
    }
}
