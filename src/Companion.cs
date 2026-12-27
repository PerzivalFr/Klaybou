using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Media;

namespace Klaybou
{
    public class Companion : Pane
    {
        const double Side = 170, Tall = 200, DragFrom = 5;

        public event Action Clicked = delegate { };
        public event Action Customizing = delegate { };
        public event Action Moved = delegate { };

        readonly Mascot mascot = new Mascot(Side, "sleep") { Cursor = Cursors.Hand };
        readonly Actor actor;
        readonly Border badge = new Border { Height = 28, CornerRadius = new CornerRadius(14), Padding = new Thickness(12, 0, 12, 1), BorderThickness = new Thickness(1), HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, -26, 0, 0) };
        readonly StackPanel content = new StackPanel { VerticalAlignment = VerticalAlignment.Bottom, Width = Side, Height = Tall };
        readonly List<StateMark> marks = new List<StateMark>();
        string badgeKey = "";
        Point grabbed;
        bool dragging;

        public Companion()
        {
            Title = Settings.DefaultName;
            Ui.Overlay(this);
            actor = new Actor(mascot);
            Ui.Font(content);
            content.Children.Add(mascot);
            content.Children.Add(badge);
            Content = content;
            Ui.OnDrag(mascot, Grab, Drag, Release);
            Ui.OnRightClick(content, () => Customizing());
            Ui.OnPress(badge, () => Clicked());
            Restyle();
        }

        public int Rate { get { return Math.Max(actor.Rate, marks.Count > 0 && !Settings.Flat ? 12 : 0); } }

        public Rect Spot { get { return new Rect(Left, Top, Width, Height); } }

        public void Restyle()
        {
            Ui.Scale(content, Settings.Size);
            Width = Side * Settings.Size;
            Height = Tall * Settings.Size;
            var room = Ui.Room;
            Left = room.Left + Settings.FreeX * Math.Max(0, room.Width - Width);
            Top = room.Top + Settings.FreeY * Math.Max(0, room.Height - Height);
            badge.Background = Look.Panel;
            badge.BorderBrush = Look.Rim.Brush;
            badgeKey = "";
            actor.Forget();
        }

        public void Update(List<Session> sessions, Card card, bool music)
        {
            Func<State, int> count = state => sessions.Count(s => s.State == state);
            if (card != null) actor.Act(card);
            else actor.Mood(count(State.Working), count(State.Waiting), music);

            var shown = new[] { State.Waiting, State.Working, State.Done }.Where(s => count(s) > 0).ToList();
            var key = string.Join("/", shown.Select(s => s + ":" + count(s))) + "|" + Settings.White;
            if (key == badgeKey) return;
            badgeKey = key;
            marks.Clear();
            var row = new StackPanel { Orientation = Orientation.Horizontal };
            foreach (var state in shown)
            {
                var mark = new StateMark(state, new Thickness(row.Children.Count == 0 ? 0 : 12, 1, 6, 0));
                marks.Add(mark);
                row.Children.Add(mark);
                var number = Look.Label(count(state).ToString(), 13, Look.Text);
                number.FontWeight = FontWeights.SemiBold;
                row.Children.Add(number);
            }
            badge.Child = row;
            Ui.Show(badge, shown.Count > 0);
        }

        public void Tick(double seconds)
        {
            actor.Tick(seconds);
            if (!Settings.Flat) foreach (var mark in marks) mark.Tick(seconds);
        }

        void Grab(Point at)
        {
            grabbed = at;
            dragging = false;
        }

        void Drag(Point at)
        {
            double x = (at.X - grabbed.X) * Settings.Size, y = (at.Y - grabbed.Y) * Settings.Size;
            if (!dragging && x * x + y * y < DragFrom * DragFrom) return;
            dragging = true;
            var room = Ui.Room;
            Left = Math.Max(room.Left, Math.Min(room.Right - Width, Left + x));
            Top = Math.Max(room.Top, Math.Min(room.Bottom - Height, Top + y));
            Moved();
        }

        void Release()
        {
            if (!dragging) { Clicked(); return; }
            var room = Ui.Room;
            Settings.FreeX = (Left - room.Left) / Math.Max(1, room.Width - Width);
            Settings.FreeY = (Top - room.Top) / Math.Max(1, room.Height - Height);
            Settings.Save();
        }
    }
}
