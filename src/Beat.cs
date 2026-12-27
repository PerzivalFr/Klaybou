using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Threading;
using Microsoft.Win32.SafeHandles;

namespace Klaybou
{
    // DispatcherTimer avance par pas de 15 ms et fait sauter des images ; ce métronome tombe juste à la milliseconde.
    public class Beat
    {
        const double LongestStep = 0.6;

        public event Action<double> Tick = delegate { };

        readonly Dispatcher dispatcher = Dispatcher.CurrentDispatcher;
        readonly AutoResetEvent changed = new AutoResetEvent(false);
        double interval = 1;
        volatile bool running;
        int waiting;
        Thread worker;

        public double Interval
        {
            get { return interval; }
            set
            {
                if (value == interval) return;
                interval = value;
                changed.Set();
            }
        }

        public bool Running
        {
            get { return running; }
            set
            {
                if (value == running) return;
                running = value;
                changed.Set();
                if (!value) return;
                worker = new Thread(Run) { IsBackground = true, Priority = ThreadPriority.AboveNormal };
                worker.Start();
            }
        }

        void Run()
        {
            using (var alarm = Alarm())
            {
                var handles = new WaitHandle[] { changed, alarm };
                var clock = Stopwatch.StartNew();
                double last = 0, due = interval;
                while (running && Thread.CurrentThread == worker)
                {
                    var wait = -(long)(Math.Max(0, due - clock.Elapsed.TotalSeconds) * 1e7);
                    SetWaitableTimer(alarm.SafeWaitHandle, ref wait, 0, IntPtr.Zero, IntPtr.Zero, false);
                    if (WaitHandle.WaitAny(handles) == 0)
                    {
                        due = Math.Min(due, clock.Elapsed.TotalSeconds + interval);
                        continue;
                    }
                    if (!running || Thread.CurrentThread != worker) return;
                    var pace = interval;
                    var beats = Math.Max(1, Math.Round((due - last) / pace));
                    if (Interlocked.CompareExchange(ref waiting, 1, 0) == 0)
                    {
                        last = due;
                        var step = Math.Min(LongestStep, beats * pace);
                        dispatcher.BeginInvoke(DispatcherPriority.Render, new Action(() =>
                        {
                            Interlocked.Exchange(ref waiting, 0);
                            if (running) Tick(step);
                        }));
                    }
                    due += pace;
                    var now = clock.Elapsed.TotalSeconds;
                    if (due < now) due = now;
                }
            }
        }

        static WaitHandle Alarm()
        {
            const int highResolution = 2, access = 0x1F0003;
            var handle = CreateWaitableTimerEx(IntPtr.Zero, null, highResolution, access);
            if (handle.IsInvalid) handle = CreateWaitableTimerEx(IntPtr.Zero, null, 0, access);
            return new AutoResetEvent(false) { SafeWaitHandle = handle };
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern SafeWaitHandle CreateWaitableTimerEx(IntPtr security, string name, int flags, int access);
        [DllImport("kernel32.dll")] static extern bool SetWaitableTimer(SafeWaitHandle timer, ref long due, int period, IntPtr done, IntPtr context, bool resume);
    }
}
