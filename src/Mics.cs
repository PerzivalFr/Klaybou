using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;

namespace Klaybou
{
    public static class Mics
    {
        const int Capture = 1, Active = 1;

        public static List<KeyValuePair<string, string>> All()
        {
            var found = new List<KeyValuePair<string, string>>();
            try
            {
                IMMDeviceCollection devices;
                int count;
                if (((IMMDeviceEnumerator)new MMDeviceEnumerator()).EnumAudioEndpoints(Capture, Active, out devices) != 0 || devices.GetCount(out count) != 0) return found;
                for (var i = 0; i < count; i++)
                {
                    IMMDevice device;
                    string id;
                    if (devices.Item(i, out device) == 0 && device.GetId(out id) == 0) found.Add(new KeyValuePair<string, string>(id, NameOf(device)));
                }
            }
            catch (COMException) { }
            return found;
        }

        static string NameOf(IMMDevice device)
        {
            IPropertyStore store;
            if (device.OpenPropertyStore(0, out store) != 0) return "Micro";
            var key = new PropertyKey { Format = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Id = 14 };
            PropertyValue value;
            if (store.GetValue(ref key, out value) != 0) return "Micro";
            try { return value.Kind == 31 ? Marshal.PtrToStringUni(value.Text) : "Micro"; }
            finally { PropVariantClear(ref value); }
        }

        // Null si aucun micro n'est choisi, ou s'il est débranché : celui de Windows prend alors le relais.
        public static string Chosen { get { return Settings.Mic != "" && All().Any(m => m.Key == Settings.Mic) ? Settings.Mic : null; } }

        internal static IMMDevice Device()
        {
            IMMDevice device;
            var devices = (IMMDeviceEnumerator)new MMDeviceEnumerator();
            var chosen = Chosen;
            if (chosen != null && devices.GetDevice(chosen, out device) == 0) return device;
            return devices.GetDefaultAudioEndpoint(Capture, 0, out device) == 0 ? device : null;
        }

        // Le même réglage que Paramètres Windows > Son > Mélangeur de volume, qui n'a pas d'API publique.
        public static bool Route(string processName, string id)
        {
            var routed = false;
            foreach (var process in Process.GetProcessesByName(processName))
                using (process) routed |= Route((uint)process.Id, id);
            return routed;
        }

        public static bool Route(uint pid, string id)
        {
            IntPtr name = IntPtr.Zero, device = IntPtr.Zero;
            try
            {
                const string factory = "Windows.Media.Internal.AudioPolicyConfig";
                object raw;
                var iid = typeof(IAudioPolicyConfig).GUID;
                if (WindowsCreateString(factory, factory.Length, out name) != 0 || RoGetActivationFactory(name, ref iid, out raw) != 0) return false;
                if (!string.IsNullOrEmpty(id))
                {
                    var path = @"\\?\SWD#MMDEVAPI#" + id + "#{2eef81be-33fa-4800-9670-1cd474972c3f}";
                    WindowsCreateString(path, path.Length, out device);
                }
                var policy = (IAudioPolicyConfig)raw;
                return policy.SetPersistedDefaultAudioEndpoint(pid, Capture, 0, device) == 0 & policy.SetPersistedDefaultAudioEndpoint(pid, Capture, 1, device) == 0;
            }
            catch (COMException) { return false; }
            catch (InvalidCastException) { return false; }
            catch (EntryPointNotFoundException) { return false; }
            finally
            {
                WindowsDeleteString(name);
                WindowsDeleteString(device);
            }
        }

        [DllImport("ole32.dll")] static extern int PropVariantClear(ref PropertyValue value);
        [DllImport("combase.dll", CharSet = CharSet.Unicode)] static extern int WindowsCreateString(string text, int length, out IntPtr handle);
        [DllImport("combase.dll")] static extern int WindowsDeleteString(IntPtr handle);
        [DllImport("combase.dll")] static extern int RoGetActivationFactory(IntPtr name, ref Guid iid, [MarshalAs(UnmanagedType.IUnknown)] out object factory);
    }

    public class MicStream : Stream
    {
        const int Rate = 16000, Buffers = 4, BufferBytes = Rate / 10, HeaderDone = 1, EventCallback = 0x50000;

        readonly Queue<byte> heard = new Queue<byte>();
        readonly AutoResetEvent filled = new AutoResetEvent(false);
        readonly IntPtr[] headers = new IntPtr[Buffers];
        readonly IntPtr memory = Marshal.AllocHGlobal(Buffers * BufferBytes);
        readonly Thread worker;
        IntPtr input;
        volatile bool closed;

        public MicStream(string id)
        {
            var format = new WaveFormat { Tag = 1, Channels = 1, Rate = Rate, BytesPerSecond = Rate * 2, Align = 2, Bits = 16 };
            var index = IndexOf(id);
            if (index < 0 || waveInOpen(out input, index, ref format, filled.SafeWaitHandle.DangerousGetHandle(), IntPtr.Zero, EventCallback) != 0)
            {
                Marshal.FreeHGlobal(memory);
                throw new IOException("microphone");
            }
            var size = Marshal.SizeOf(typeof(WaveHeader));
            for (var i = 0; i < Buffers; i++)
            {
                headers[i] = Marshal.AllocHGlobal(size);
                Marshal.StructureToPtr(new WaveHeader { Data = memory + i * BufferBytes, Length = BufferBytes }, headers[i], false);
                waveInPrepareHeader(input, headers[i], size);
                waveInAddBuffer(input, headers[i], size);
            }
            worker = new Thread(Pump) { IsBackground = true };
            worker.Start();
            waveInStart(input);
        }

        static int IndexOf(string id)
        {
            for (var i = 0; i < waveInGetNumDevs(); i++)
            {
                int size;
                if (waveInMessage((IntPtr)i, 0x812, out size, IntPtr.Zero) != 0) continue;
                var text = Marshal.AllocHGlobal(size);
                try { if (waveInMessage((IntPtr)i, 0x811, text, (IntPtr)size) == 0 && Marshal.PtrToStringUni(text) == id) return i; }
                finally { Marshal.FreeHGlobal(text); }
            }
            return -1;
        }

        void Pump()
        {
            var size = Marshal.SizeOf(typeof(WaveHeader));
            var bytes = new byte[BufferBytes];
            for (var next = 0; !closed;)
            {
                filled.WaitOne(200);
                while (!closed)
                {
                    var header = (WaveHeader)Marshal.PtrToStructure(headers[next], typeof(WaveHeader));
                    if ((header.Flags & HeaderDone) == 0) break;
                    Marshal.Copy(header.Data, bytes, 0, header.Recorded);
                    lock (heard)
                    {
                        for (var i = 0; i < header.Recorded; i++) heard.Enqueue(bytes[i]);
                        while (heard.Count > Rate * 2 * 5) heard.Dequeue();
                        Monitor.PulseAll(heard);
                    }
                    waveInAddBuffer(input, headers[next], size);
                    next = (next + 1) % Buffers;
                }
            }
        }

        public override int Read(byte[] buffer, int offset, int count)
        {
            lock (heard)
            {
                while (heard.Count < count && !closed) Monitor.Wait(heard, 200);
                if (closed) return 0;
                for (var i = 0; i < count; i++) buffer[offset + i] = heard.Dequeue();
                return count;
            }
        }

        protected override void Dispose(bool disposing)
        {
            if (closed) return;
            closed = true;
            lock (heard) Monitor.PulseAll(heard);
            worker.Join(1000);
            waveInReset(input);
            foreach (var header in headers)
            {
                waveInUnprepareHeader(input, header, Marshal.SizeOf(typeof(WaveHeader)));
                Marshal.FreeHGlobal(header);
            }
            waveInClose(input);
            Marshal.FreeHGlobal(memory);
            base.Dispose(disposing);
        }

        public override bool CanRead { get { return true; } }
        public override bool CanSeek { get { return false; } }
        public override bool CanWrite { get { return false; } }
        public override long Length { get { return -1; } }
        public override long Position { get { return 0; } set { } }
        public override void Flush() { }
        public override long Seek(long offset, SeekOrigin origin) { return 0; }
        public override void SetLength(long value) { }
        public override void Write(byte[] buffer, int offset, int count) { }

        [StructLayout(LayoutKind.Sequential, Pack = 2)]
        struct WaveFormat { public short Tag, Channels; public int Rate, BytesPerSecond; public short Align, Bits, Extra; }

        [StructLayout(LayoutKind.Sequential)]
        struct WaveHeader { public IntPtr Data; public int Length, Recorded; public IntPtr User; public int Flags, Loops; public IntPtr Next, Reserved; }

        [DllImport("winmm.dll")] static extern int waveInGetNumDevs();
        [DllImport("winmm.dll")] static extern int waveInMessage(IntPtr device, int message, out int first, IntPtr second);
        [DllImport("winmm.dll")] static extern int waveInMessage(IntPtr device, int message, IntPtr first, IntPtr second);
        [DllImport("winmm.dll")] static extern int waveInOpen(out IntPtr input, int device, ref WaveFormat format, IntPtr callback, IntPtr instance, int flags);
        [DllImport("winmm.dll")] static extern int waveInPrepareHeader(IntPtr input, IntPtr header, int size);
        [DllImport("winmm.dll")] static extern int waveInUnprepareHeader(IntPtr input, IntPtr header, int size);
        [DllImport("winmm.dll")] static extern int waveInAddBuffer(IntPtr input, IntPtr header, int size);
        [DllImport("winmm.dll")] static extern int waveInStart(IntPtr input);
        [DllImport("winmm.dll")] static extern int waveInReset(IntPtr input);
        [DllImport("winmm.dll")] static extern int waveInClose(IntPtr input);
    }

    [StructLayout(LayoutKind.Sequential)]
    struct PropertyKey { public Guid Format; public int Id; }

    [StructLayout(LayoutKind.Sequential)]
    struct PropertyValue { public short Kind, A, B, C; public IntPtr Text, Rest; }

    [ComImport, Guid("886d8eeb-8cf2-4446-8d02-cdba1dbdcf99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IPropertyStore
    {
        [PreserveSig] int GetCount(out int count);
        [PreserveSig] int GetAt(int index, out PropertyKey key);
        [PreserveSig] int GetValue(ref PropertyKey key, out PropertyValue value);
    }

    [ComImport, Guid("ab3d4648-e242-459f-b02f-541c70306324"), InterfaceType(ComInterfaceType.InterfaceIsIInspectable)]
    interface IAudioPolicyConfig
    {
        void Skip1(); void Skip2(); void Skip3(); void Skip4(); void Skip5(); void Skip6(); void Skip7(); void Skip8(); void Skip9(); void Skip10();
        void Skip11(); void Skip12(); void Skip13(); void Skip14(); void Skip15(); void Skip16(); void Skip17(); void Skip18(); void Skip19();
        [PreserveSig] int SetPersistedDefaultAudioEndpoint(uint process, int flow, int role, IntPtr device);
    }
}
