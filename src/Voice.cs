using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Speech.AudioFormat;
using System.Speech.Recognition;
using System.Text.RegularExpressions;
using System.Threading;

namespace Klaybou
{
    public enum CallPhase { Connecting, Live, Closing, Ended }

    public class VoiceCall
    {
        static readonly TimeSpan SilenceLimit = TimeSpan.FromSeconds(30);
        static readonly TimeSpan SilenceLimitWithItem = TimeSpan.FromSeconds(60);
        static readonly TimeSpan Countdown = TimeSpan.FromSeconds(10);
        static readonly TimeSpan Warning = TimeSpan.FromSeconds(3), ReportWait = TimeSpan.FromSeconds(75), SilenceAfterReport = TimeSpan.FromSeconds(15);

        public readonly Session Session;
        public volatile CallPhase Phase = CallPhase.Connecting;
        public volatile string Status = Say.It("J'ouvre l'appel…");
        public volatile float Level;
        public volatile bool ClaudeTalking;
        DateTime liveSince = DateTime.UtcNow;

        volatile bool hangUp;
        public volatile bool ItemOpen, ItemDone;

        string Invitation
        {
            get { return ItemOpen ? Say.It("Dis « c'est bon » pour fermer, ou « raccroche ».") : Session.State == State.Waiting ? Say.It("Je t'écoute. Dis « c'est bon » pour raccrocher, ou ne dis plus rien.") : Say.It("Demande-moi où j'en suis. Dis « c'est bon » pour raccrocher, ou ne dis plus rien."); }
        }

        readonly string home;
        readonly bool reports;
        public volatile bool Asked;

        public VoiceCall(Session session, string home, bool reports = false)
        {
            Session = session;
            this.home = home;
            this.reports = reports;
            if (reports) Status = Say.It("J'ai fini. Je t'appelle pour te raconter…");
        }

        public void Start()
        {
            var thread = new Thread(Run) { IsBackground = true };
            thread.SetApartmentState(ApartmentState.MTA);
            thread.Start();
        }

        public void HangUp() { hangUp = true; }

        public TimeSpan Length { get { return Phase == CallPhase.Connecting ? TimeSpan.Zero : DateTime.UtcNow - liveSince; } }

        void Run()
        {
            try
            {
                Log(reports ? "call to report" : "call requested");
                for (var until = DateTime.UtcNow + Warning; reports && DateTime.UtcNow < until; Thread.Sleep(80))
                    if (hangUp) { End(Say.It("Annulé.")); return; }
                using (var app = ClaudeApp.Connect(Log))
                {
                    if (app == null) { End(Say.It("L'app Claude n'est pas ouverte.")); return; }
                    if (app.InCall)
                    {
                        Status = Say.It("Je change d'appel…");
                        if (!app.EndCall()) { End(Say.It("Un appel est déjà ouvert et je n'arrive pas à le couper.")); return; }
                        Status = Say.It("J'ouvre l'appel…");
                    }
                    if (hangUp) { End(Say.It("Annulé.")); return; }
                    if (reports)
                    {
                        var refusal = app.Report(Session, Say.It("Résume-moi à voix haute, en deux phrases, ce que tu viens de finir et ce dont tu as besoin de ma part."));
                        if (refusal != null) { End(refusal); return; }
                        Asked = true;
                    }
                    var mic = Mics.Chosen;
                    if (mic != null) Log(Mics.Route("claude", mic) ? "microphone chosen" : "microphone not changed");
                    var problem = app.StartCall(Session);
                    if (problem != null) { End(problem); return; }

                    liveSince = DateTime.UtcNow;
                    Move(CallPhase.Live, Invitation);
                    if (!Listen(app)) { End(Say.It("Appel terminé.")); return; }

                    Move(CallPhase.Closing, Say.It("Je raccroche…"));
                    End(app.EndCall() ? Say.It("Appel terminé.") : Say.It("Je n'ai pas pu raccrocher : fais-le dans l'app Claude."));
                }
            }
            catch (Exception e)
            {
                Log("error " + e.GetType().Name + " " + e.Message);
                End(Say.It("L'appel n'a pas pu s'ouvrir. Ouvre la session dans l'app Claude."));
            }
        }

        bool Listen(ClaudeApp app)
        {
            using (var ear = new Ear())
            using (var speaker = new ClaudeSpeaker())
            {
                var hearing = ear.Start();
                Log(!hearing ? "no microphone" : ear.Understands ? "listening" : "listening, level only");
                var lastVoice = DateTime.UtcNow;
                var lastClaude = DateTime.MinValue;
                var opened = DateTime.UtcNow;
                var told = !reports;
                var lastCheck = DateTime.UtcNow;
                var hadItem = false;
                var answered = false;
                var subtitles = new Subtitles(home, Session.Id);
                var orders = new Orders();
                DateTime? farewell = null;
                DateTime farewellSaid = DateTime.MinValue, resumed = DateTime.MinValue;
                var lastRead = DateTime.UtcNow;

                while (true)
                {
                    Thread.Sleep(80);
                    var now = DateTime.UtcNow;
                    if (hangUp) return true;
                    app.ReleaseIfInFront();

                    if (now - lastCheck > TimeSpan.FromSeconds(1.5))
                    {
                        lastCheck = now;
                        if (!app.InCall) { Log("ended elsewhere"); return false; }
                    }

                    var peak = speaker.Peak();
                    var claude = peak > 0.01f;
                    if (claude) lastClaude = lastVoice = now;
                    told |= claude;
                    ClaudeTalking = claude;
                    Level = claude ? Math.Min(1, peak * 2.2f) : ear.Level;
                    if (now - lastRead > TimeSpan.FromSeconds(0.4))
                    {
                        lastRead = now;
                        foreach (var said in subtitles.Poll())
                        {
                            if (now - said.At < TimeSpan.FromSeconds(5)) lastVoice = now;
                            var order = orders.Judge(said, now, ItemOpen);
                            if (order == Order.None)
                            {
                                if (said.ByUser && Phrases.IsRequest(said.Text)) resumed = said.At;
                                continue;
                            }
                            orders.Handled(now);
                            ear.Forget();
                            Log(order == Order.HangUp ? "goodbye read" : "item closed by transcript");
                            if (order == Order.HangUp)
                            {
                                farewell = now;
                                farewellSaid = said.At;
                            }
                            else ItemDone = true;
                        }
                    }

                    if (!hearing && farewell == null)
                    {
                        Status = Say.It("Je t'écoute. Clique sur Raccrocher quand tu as fini.");
                        continue;
                    }
                    if (ear.IsSpeech) lastVoice = now;
                    if (orders.Repeats(now) && ear.ItemOkAt != null) ear.Forget();

                    if (ItemOpen != hadItem)
                    {
                        hadItem = ItemOpen;
                        lastVoice = now;
                    }
                    if (!ItemOpen && ear.ItemOkAt != null && ear.GoodbyeAt == null) ear.Forget();
                    if (ItemOpen && ear.ItemOkAt != null)
                    {
                        if (ear.ItemOkAt.Value - lastClaude >= TimeSpan.FromSeconds(0.3) || lastClaude > ear.ItemOkAt.Value)
                        {
                            Log("item closed by voice");
                            orders.Handled(now);
                            ItemDone = true;
                            lastVoice = now;
                        }
                        ear.Forget();
                        continue;
                    }

                    var claudeQuiet = now - lastClaude > TimeSpan.FromSeconds(2);
                    var goodbye = farewell ?? ear.GoodbyeAt;
                    if (farewell == null && goodbye != null && goodbye.Value - lastClaude < TimeSpan.FromSeconds(0.3) && lastClaude < goodbye.Value)
                    {
                        ear.Forget();
                        goodbye = null;
                    }
                    if (goodbye != null && (farewell != null ? resumed > farewellSaid : ear.TalkedAt > goodbye.Value || resumed > goodbye.Value))
                    {
                        Log("goodbye withdrawn");
                        ear.Forget();
                        farewell = goodbye = null;
                    }
                    if (goodbye != null)
                    {
                        Status = Say.It("C'est noté, je raccroche.");
                        var since = now - goodbye.Value;
                        if ((since > TimeSpan.FromSeconds(3) && claudeQuiet) || since > TimeSpan.FromSeconds(15))
                        {
                            Log("goodbye heard");
                            return true;
                        }
                        continue;
                    }

                    if (!told && now - opened < ReportWait)
                    {
                        Status = Say.It("Je prépare mon résumé…");
                        lastVoice = now;
                        continue;
                    }
                    var silence = now - lastVoice;
                    if (ear.IsSpeech) answered = true;
                    var limit = ItemOpen ? SilenceLimitWithItem : reports && !answered ? SilenceAfterReport : SilenceLimit;
                    if (silence >= limit) { Log("silence"); return true; }
                    Status = silence >= limit - Countdown
                        ? string.Format(Say.It("Plus personne ? Je raccroche dans {0} s."), Math.Ceiling((limit - silence).TotalSeconds))
                        : Invitation;
                }
            }
        }

        void Move(CallPhase phase, string status)
        {
            Status = status;
            Phase = phase;
            Log(phase.ToString());
        }

        void End(string status)
        {
            Log("end: " + status);
            Status = status;
            Phase = CallPhase.Ended;
        }

        public static void Log(string line)
        {
            try { File.AppendAllText(Path.Combine(Setup.Data, "overlay.log"), DateTime.Now.ToString("HH:mm:ss ") + line + "\r\n"); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
    }

    public class Ear : IDisposable
    {
        readonly Phrases phrases = Phrases.Spoken;
        readonly MicMeter meter = new MicMeter();
        SpeechRecognitionEngine engine;
        MicStream stream;
        readonly object gate = new object();
        DateTime? goodbyeAt, itemOkAt;
        DateTime talkedAt = DateTime.MinValue;

        public bool Understands { get { return engine != null; } }

        public bool IsSpeech { get { return engine != null ? engine.AudioState == AudioState.Speech : meter.IsSpeech; } }

        public float Level { get { return engine == null ? meter.Level : Math.Min(1, engine.AudioLevel / 45f); } }

        public DateTime? GoodbyeAt { get { lock (gate) return goodbyeAt; } }

        public DateTime TalkedAt { get { lock (gate) return talkedAt; } }

        public DateTime? ItemOkAt { get { lock (gate) return itemOkAt; } }

        public void Forget() { lock (gate) goodbyeAt = itemOkAt = null; }

        public bool Start()
        {
            try
            {
                Prepare();
                var chosen = Mics.Chosen;
                if (chosen == null) engine.SetInputToDefaultAudioDevice();
                else engine.SetInputToAudioStream(stream = new MicStream(chosen), new SpeechAudioFormatInfo(16000, AudioBitsPerSample.Sixteen, AudioChannel.Mono));
                engine.RecognizeAsync(RecognizeMode.Multiple);
                return true;
            }
            catch (Exception)
            {
                Dispose();
                return meter.Works;
            }
        }

        public List<string> HearFile(string wav)
        {
            var heard = new List<string>();
            using (var done = new ManualResetEvent(false))
            {
                Prepare();
                engine.SpeechRecognized += (s, e) => heard.Add(e.Result.Text + " (" + e.Result.Confidence.ToString("0.00") + ")" + (IsGoodbye(e.Result) ? " => FIN" : "") + (IsItemOk(e.Result) ? " => IMAGE" : ""));
                engine.RecognizeCompleted += (s, e) => done.Set();
                engine.SetInputToWaveFile(wav);
                engine.RecognizeAsync(RecognizeMode.Multiple);
                done.WaitOne(TimeSpan.FromSeconds(20));
            }
            return heard;
        }

        void Prepare()
        {
            var recognizer = phrases.Recognizer();
            if (recognizer == null) throw new InvalidOperationException("no recognizer");
            engine = new SpeechRecognitionEngine(recognizer);
            engine.LoadGrammar(new Grammar(phrases.Commands(recognizer.Culture)) { Name = "commands" });
            engine.LoadGrammar(new DictationGrammar { Name = "dictation" });
            engine.EndSilenceTimeout = TimeSpan.FromSeconds(0.6);
            engine.SpeechRecognized += (s, e) =>
            {
                lock (gate)
                {
                    if (IsGoodbye(e.Result)) goodbyeAt = DateTime.UtcNow;
                    if (IsItemOk(e.Result)) itemOkAt = DateTime.UtcNow;
                    if (!IsGoodbye(e.Result) && !IsItemOk(e.Result) && e.Result.Confidence >= 0.4 && Phrases.IsRequest(e.Result.Text)) talkedAt = DateTime.UtcNow;
                }
            };
        }

        bool IsGoodbye(RecognitionResult result) { return result.Confidence >= 0.55 && phrases.IsGoodbye(result.Text); }

        bool IsItemOk(RecognitionResult result) { return result.Confidence >= 0.55 && phrases.IsItemOk(result.Text); }

        public void Dispose()
        {
            if (stream != null) stream.Dispose();
            stream = null;
            if (engine != null) engine.Dispose();
            engine = null;
        }
    }

    public class MicMeter
    {
        const double MaxNoise = 0.06;

        double floor = 0.02;
        IAudioMeterInformation meter;
        bool searched;

        public float Level { get; private set; }

        public bool Works { get { return Find() != null; } }

        public bool IsSpeech
        {
            get
            {
                float peak;
                if (Find() == null || meter.GetPeakValue(out peak) != 0) return true;
                Level = Math.Min(1, peak * 2.2f);
                return Hear(peak);
            }
        }

        public bool Hear(double peak)
        {
            floor = Math.Min(MaxNoise, floor + (peak - floor) * (peak < floor ? 0.2 : 0.004));
            return peak > Math.Max(0.02, floor * 3);
        }

        IAudioMeterInformation Find()
        {
            if (searched) return meter;
            searched = true;
            try
            {
                var device = Mics.Device();
                object raw;
                var id = typeof(IAudioMeterInformation).GUID;
                if (device != null && device.Activate(ref id, 23, IntPtr.Zero, out raw) == 0) meter = raw as IAudioMeterInformation;
            }
            catch (COMException) { }
            return meter;
        }
    }

    public class ClaudeSpeaker : IDisposable
    {
        readonly List<IAudioMeterInformation> meters = new List<IAudioMeterInformation>();
        DateTime listedAt = DateTime.MinValue;

        public float Peak()
        {
            var highest = 0f;
            try
            {
                if (DateTime.UtcNow - listedAt > TimeSpan.FromSeconds(3)) List();
                foreach (var m in meters)
                {
                    float peak;
                    if (m.GetPeakValue(out peak) == 0) highest = Math.Max(highest, peak);
                }
            }
            catch (COMException) { listedAt = DateTime.MinValue; }
            return highest;
        }

        void List()
        {
            meters.Clear();
            listedAt = DateTime.UtcNow;
            IMMDevice device;
            Marshal.ThrowExceptionForHR(((IMMDeviceEnumerator)new MMDeviceEnumerator()).GetDefaultAudioEndpoint(0, 1, out device));
            meters.AddRange(AudioSessions.Of(device).Select(s => s.Meter).Where(m => m != null));
        }

        public void Dispose() { meters.Clear(); }
    }

    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")]
    class MMDeviceEnumerator { }

    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceEnumerator
    {
        [PreserveSig] int EnumAudioEndpoints(int flow, int mask, out IMMDeviceCollection devices);
        [PreserveSig] int GetDefaultAudioEndpoint(int flow, int role, out IMMDevice device);
        [PreserveSig] int GetDevice([MarshalAs(UnmanagedType.LPWStr)] string id, out IMMDevice device);
    }

    [ComImport, Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceCollection
    {
        [PreserveSig] int GetCount(out int count);
        [PreserveSig] int Item(int index, out IMMDevice device);
    }

    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDevice
    {
        [PreserveSig] int Activate(ref Guid id, int context, IntPtr parameters, [MarshalAs(UnmanagedType.IUnknown)] out object result);
        [PreserveSig] int OpenPropertyStore(int access, out IPropertyStore store);
        [PreserveSig] int GetId([MarshalAs(UnmanagedType.LPWStr)] out string id);
    }

    [ComImport, Guid("77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioSessionManager2
    {
        [PreserveSig] int GetAudioSessionControl(IntPtr id, int flags, out IntPtr control);
        [PreserveSig] int GetSimpleAudioVolume(IntPtr id, int flags, out IntPtr volume);
        [PreserveSig] int GetSessionEnumerator(out IAudioSessionEnumerator sessions);
    }

    [ComImport, Guid("E2F5BB11-0570-40CA-ACDD-3AA01277DEE8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioSessionEnumerator
    {
        [PreserveSig] int GetCount(out int count);
        [PreserveSig] int GetSession(int index, [MarshalAs(UnmanagedType.IUnknown)] out object session);
    }

    [ComImport, Guid("BFB7FF88-7239-4FC9-8FA2-07C950BE9C6D"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioSessionControl2
    {
        [PreserveSig] int GetState(out int state);
        [PreserveSig] int GetDisplayName(out IntPtr name);
        [PreserveSig] int SetDisplayName(IntPtr name, IntPtr context);
        [PreserveSig] int GetIconPath(out IntPtr path);
        [PreserveSig] int SetIconPath(IntPtr path, IntPtr context);
        [PreserveSig] int GetGroupingParam(out Guid group);
        [PreserveSig] int SetGroupingParam(ref Guid group, IntPtr context);
        [PreserveSig] int RegisterAudioSessionNotification(IntPtr client);
        [PreserveSig] int UnregisterAudioSessionNotification(IntPtr client);
        [PreserveSig] int GetSessionIdentifier(out IntPtr id);
        [PreserveSig] int GetSessionInstanceIdentifier(out IntPtr id);
        [PreserveSig] int GetProcessId(out uint pid);
    }

    [ComImport, Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioMeterInformation
    {
        [PreserveSig] int GetPeakValue(out float peak);
    }
}
