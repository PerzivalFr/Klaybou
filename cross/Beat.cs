using System;
using System.Diagnostics;

namespace Klaybou;

public class Beat
{
    public event Action<double> Tick = delegate { };

    readonly DispatcherTimer timer = new(DispatcherPriority.Render);
    readonly Stopwatch clock = new();

    public Beat()
    {
        timer.Tick += (_, _) =>
        {
            var beats = Math.Max(1, Math.Round(clock.Elapsed.TotalSeconds / Interval));
            clock.Restart();
            Tick(Math.Min(0.6, beats * Interval));
        };
    }

    public double Interval
    {
        get => timer.Interval.TotalSeconds;
        set { if (value != Interval) timer.Interval = TimeSpan.FromSeconds(value); }
    }

    public bool Running
    {
        get => timer.IsEnabled;
        set
        {
            if (value == timer.IsEnabled) return;
            clock.Restart();
            timer.IsEnabled = value;
        }
    }
}
