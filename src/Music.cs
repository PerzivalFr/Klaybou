using System;
using System.Linq;
using System.Threading;
using Windows.Foundation;
using Windows.Media;
using Windows.Media.Control;

namespace Klaybou
{
    public static class Music
    {
        static GlobalSystemMediaTransportControlsSessionManager manager;

        public static bool IsPlaying()
        {
            try
            {
                if (manager == null) manager = Connect();
                return manager.GetSessions().Select(s => s.GetPlaybackInfo()).Any(i => i != null
                    && i.PlaybackStatus == GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing
                    && i.PlaybackType == MediaPlaybackType.Music);
            }
            catch (Exception)
            {
                manager = null;
                return false;
            }
        }

        static GlobalSystemMediaTransportControlsSessionManager Connect()
        {
            var request = GlobalSystemMediaTransportControlsSessionManager.RequestAsync();
            if (!SpinWait.SpinUntil(() => request.Status != AsyncStatus.Started, 3000)) throw new TimeoutException();
            return request.GetResults();
        }
    }
}
