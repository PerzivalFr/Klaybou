using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Media;

namespace Klaybou
{
    public class Drawn : FrameworkElement { }

    public class Pane : Window { }

    public class Glyph : TextBlock
    {
        static readonly FontFamily Font = new FontFamily("Segoe Fluent Icons, Segoe MDL2 Assets");

        public Glyph(string text, double size)
        {
            Text = text;
            FontSize = size;
            FontFamily = Font;
        }
    }

    public static class Strokes
    {
        // Avalonia veut une fin explicite pour chaque figure, WPF non.
        public static void Finish(this StreamGeometryContext context, bool closed) { }
    }

    // Tout ce qui diffère entre WPF et Avalonia passe par ici ; cross/Ui.cs est le pendant pour Linux et macOS.
    public static class Ui
    {
        public const SweepDirection Back = SweepDirection.Counterclockwise;

        public const bool Calls = true;

        public static readonly bool AnswersByPage = false, SkipsAlone = true;

        public static readonly KeyValuePair<string, string>[] Shortcuts =
        {
            new KeyValuePair<string, string>("talk", "Parler ou raccrocher"), new KeyValuePair<string, string>("list", "Ouvrir ou replier la liste"), new KeyValuePair<string, string>("close", "Refuser ou fermer la carte")
        };

        public static string KeyLabel(string text) { return Klaybou.Shortcuts.Label(text); }

        public static bool KeyTaken(string name) { return Klaybou.Shortcuts.IsTaken(name); }

        public static void PauseKeys(bool on) { Klaybou.Shortcuts.Pause(on); }

        // Donne la combinaison pressée, « Escape », ou rien si elle ne convient pas. La réponse dit si elle a servi.
        public static void OnShortcut(Window window, Func<string, bool> use)
        {
            window.PreviewKeyDown += (s, e) =>
            {
                var key = e.Key == Key.System ? e.SystemKey : e.Key;
                if (!Klaybou.Shortcuts.IsModifier(key)) e.Handled = use(key == Key.Escape ? "Escape" : Klaybou.Shortcuts.Write(Keyboard.Modifiers, key));
            };
        }

        public static List<KeyValuePair<string, string>> Mics { get { return Klaybou.Mics.All(); } }

        static readonly Lazy<ImageSource> icon = new Lazy<ImageSource>(() =>
        {
            using (var file = typeof(Ui).Assembly.GetManifestResourceStream("klaybou.ico")) return System.Windows.Media.Imaging.BitmapFrame.Create(file, System.Windows.Media.Imaging.BitmapCreateOptions.None, System.Windows.Media.Imaging.BitmapCacheOption.OnLoad);
        });

        public static Color Rgb(byte r, byte g, byte b) { return Color.FromRgb(r, g, b); }

        public static Rect Room { get { return SystemParameters.WorkArea; } }

        public static void Overlay(Window window)
        {
            window.WindowStyle = WindowStyle.None;
            window.AllowsTransparency = true;
            window.Background = Brushes.Transparent;
            window.ResizeMode = ResizeMode.NoResize;
            window.ShowInTaskbar = false;
            window.ShowActivated = false;
            window.Topmost = true;
            window.SourceInitialized += (s, e) => Native.NeverTakeFocus(new System.Windows.Interop.WindowInteropHelper(window).Handle);
        }

        public static void Dialog(Window window)
        {
            window.WindowStyle = WindowStyle.None;
            window.AllowsTransparency = true;
            window.Background = Brushes.Transparent;
            window.ResizeMode = ResizeMode.NoResize;
            window.WindowStartupLocation = WindowStartupLocation.CenterScreen;
            window.Icon = icon.Value;
        }

        public static void Browse(string address) { System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(address) { UseShellExecute = true }); }

        public static void Reveal(string path) { System.Diagnostics.Process.Start(System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows), "explorer.exe"), "/select,\"" + path + "\""); }

        public static void Tip(FrameworkElement target, string text) { target.ToolTip = text; }

        public static void OnPress(FrameworkElement target, Action action)
        {
            target.MouseLeftButtonDown += (s, e) => { e.Handled = true; action(); };
        }

        public static void OnRightClick(FrameworkElement target, Action action) { target.MouseRightButtonUp += (s, e) => action(); }

        public static void OnHover(FrameworkElement target, Action enter, Action leave)
        {
            target.MouseEnter += (s, e) => enter();
            target.MouseLeave += (s, e) => leave();
        }

        public static void OnDrag(FrameworkElement target, Action<Point> press, Action<Point> move, Action release)
        {
            target.MouseLeftButtonDown += (s, e) => { target.CaptureMouse(); e.Handled = true; press(e.GetPosition(target)); };
            target.MouseMove += (s, e) => { if (target.IsMouseCaptured) move(e.GetPosition(target)); };
            target.MouseLeftButtonUp += (s, e) =>
            {
                if (!target.IsMouseCaptured) return;
                target.ReleaseMouseCapture();
                release();
            };
        }

        public static void OnKeys(TextBox box, Action enter, Action escape)
        {
            box.PreviewKeyDown += (o, e) =>
            {
                if (e.Key == Key.Escape) { e.Handled = true; escape(); }
                else if (e.Key == Key.Enter)
                {
                    e.Handled = true;
                    if (Keyboard.Modifiers != ModifierKeys.Shift) { enter(); return; }
                    box.SelectedText = "\n";
                    box.CaretIndex += 1;
                    box.SelectionLength = 0;
                }
            };
        }

        // Windows signale aussi un mouvement quand c'est l'affichage qui bouge sous une souris immobile.
        public static void OnTouch(FrameworkElement target, Action action)
        {
            var last = new Point(double.NaN, 0);
            target.PreviewMouseMove += (s, e) =>
            {
                var at = target.PointToScreen(e.GetPosition(target));
                if (at == last) return;
                last = at;
                action();
            };
            target.PreviewMouseDown += (s, e) => action();
            target.PreviewMouseWheel += (s, e) => action();
        }

        public static void OnEscape(Window window, Action action) { window.PreviewKeyDown += (s, e) => { if (e.Key == Key.Escape) action(); }; }

        public static void Focus(TextBox box) { Keyboard.Focus(box); }

        public static void MoveBy(Window window, FrameworkElement handle) { handle.MouseLeftButtonDown += (s, e) => window.DragMove(); }

        public static void KeepScroll(ScrollViewer list, double kept, Action<double> remember)
        {
            list.Loaded += (o, e) => list.ScrollToVerticalOffset(kept);
            list.ScrollChanged += (o, e) => { if (e.VerticalChange != 0) remember(e.VerticalOffset); };
        }

        public static void Scale(FrameworkElement target, double size) { target.LayoutTransform = new ScaleTransform(size, size); }

        public static void Font(DependencyObject target) { TextElement.SetFontFamily(target, Look.TextFont); }

        public static void Tabular(TextBlock text) { Typography.SetNumeralAlignment(text, FontNumeralAlignment.Tabular); }

        public static void Show(FrameworkElement target, bool shown) { target.Visibility = shown ? Visibility.Visible : Visibility.Hidden; }

        public static void Smooth(Image image) { RenderOptions.SetBitmapScalingMode(image, BitmapScalingMode.HighQuality); }

        public static void Shadow(Border frame) { frame.Effect = new System.Windows.Media.Effects.DropShadowEffect { BlurRadius = 32, ShadowDepth = 4, Opacity = 0.35 }; }

        public static void Copy(string text)
        {
            try { Clipboard.SetDataObject(text, true); }
            catch (System.Runtime.InteropServices.ExternalException) { }
        }

        public static ImageSource Snapshot(FrameworkElement scene, double width, double height, double sharpness)
        {
            scene.Measure(new Size(width, height));
            scene.Arrange(new Rect(0, 0, width, height));
            scene.UpdateLayout();
            var picture = new System.Windows.Media.Imaging.RenderTargetBitmap((int)(width * sharpness), (int)(height * sharpness), 96 * sharpness, 96 * sharpness, PixelFormats.Pbgra32);
            picture.Render(scene);
            picture.Freeze();
            return picture;
        }

        static System.IO.MemoryStream Png(ImageSource picture)
        {
            var png = new System.IO.MemoryStream();
            var encoder = new System.Windows.Media.Imaging.PngBitmapEncoder();
            encoder.Frames.Add(System.Windows.Media.Imaging.BitmapFrame.Create((System.Windows.Media.Imaging.BitmapSource)picture));
            encoder.Save(png);
            return png;
        }

        public static void Save(ImageSource picture, string file) { System.IO.File.WriteAllBytes(file, Png(picture).ToArray()); }

        public static byte[] Pixels(ImageSource picture)
        {
            var bitmap = (System.Windows.Media.Imaging.BitmapSource)picture;
            var pixels = new byte[bitmap.PixelWidth * bitmap.PixelHeight * 4];
            bitmap.CopyPixels(pixels, bitmap.PixelWidth * 4, 0);
            return pixels;
        }

        public static bool CopyFile(string file)
        {
            var data = new DataObject();
            data.SetFileDropList(new System.Collections.Specialized.StringCollection { file });
            try { Clipboard.SetDataObject(data, true); }
            catch (System.Runtime.InteropServices.ExternalException) { return false; }
            return true;
        }

        public static bool Copy(ImageSource picture)
        {
            var data = new DataObject();
            data.SetImage((System.Windows.Media.Imaging.BitmapSource)picture);
            data.SetData("PNG", Png(picture), false);
            try { Clipboard.SetDataObject(data, true); }
            catch (System.Runtime.InteropServices.ExternalException) { return false; }
            return true;
        }

        public static void Clipped(DrawingContext dc, Geometry shape, Action draw) { dc.PushClip(shape); draw(); dc.Pop(); }

        public static void Masked(DrawingContext dc, Brush mask, Rect area, Action draw) { dc.PushOpacityMask(mask); draw(); dc.Pop(); }

        public static void Faded(DrawingContext dc, double opacity, Action draw) { dc.PushOpacity(opacity); draw(); dc.Pop(); }

        public static void Lowered(DrawingContext dc, double by, Action draw) { dc.PushTransform(new TranslateTransform(0, by)); draw(); dc.Pop(); }

        public static Brush Gradient(Point from, Point to, bool absolute, params GradientStop[] stops)
        {
            var brush = new LinearGradientBrush { StartPoint = from, EndPoint = to, MappingMode = absolute ? BrushMappingMode.Absolute : BrushMappingMode.RelativeToBoundingBox };
            foreach (var stop in stops) brush.GradientStops.Add(stop);
            brush.Freeze();
            return brush;
        }

        public static Brush Glow(Color tint, byte strength) { return new RadialGradientBrush(Color.FromArgb(strength, tint.R, tint.G, tint.B), Color.FromArgb(0, tint.R, tint.G, tint.B)); }

        public static Brush Brush(Color color)
        {
            var brush = new SolidColorBrush(color);
            brush.Freeze();
            return brush;
        }

        public static Pen Pen(Brush brush, double width, bool round)
        {
            var pen = new Pen(brush, width) { LineJoin = PenLineJoin.Round };
            if (round) pen.StartLineCap = pen.EndLineCap = PenLineCap.Round;
            pen.Freeze();
            return pen;
        }

        public static Geometry Placed(Geometry shape, Matrix matrix)
        {
            var copy = shape.Clone();
            copy.Transform = new MatrixTransform(matrix);
            copy.Freeze();
            return copy;
        }

        public static Geometry Moved(Geometry shape, double x, double y)
        {
            var matrix = shape.Transform.Value;
            matrix.Translate(x, y);
            return Placed(shape, matrix);
        }

        public static Geometry Rounded(Rect rect, double radius)
        {
            var shape = new RectangleGeometry(rect, radius, radius);
            shape.Freeze();
            return shape;
        }

        public static Geometry Path(string data) { return Geometry.Parse(data); }

        public static ImageSource Picture(Action<DrawingContext> draw)
        {
            var drawing = new DrawingGroup();
            using (var dc = drawing.Open()) draw(dc);
            drawing.Freeze();
            var image = new DrawingImage(drawing);
            image.Freeze();
            return image;
        }

        public static ImageSource Frame(byte[] pixels, int size, int stride, int offset)
        {
            var frame = new System.Windows.Media.Imaging.WriteableBitmap(size, size, 96, 96, PixelFormats.Pbgra32, null);
            frame.WritePixels(new Int32Rect(0, 0, size, size), pixels, stride, offset);
            frame.Freeze();
            return frame;
        }

        public static Sheet Load(System.IO.Stream png, bool mask)
        {
            var format = mask ? PixelFormats.Gray8 : PixelFormats.Pbgra32;
            var sheet = new System.Windows.Media.Imaging.FormatConvertedBitmap(new System.Windows.Media.Imaging.PngBitmapDecoder(png, System.Windows.Media.Imaging.BitmapCreateOptions.PreservePixelFormat, System.Windows.Media.Imaging.BitmapCacheOption.OnLoad).Frames[0], format, null, 0);
            var bytes = mask ? 1 : 4;
            var pixels = new byte[sheet.PixelWidth * sheet.PixelHeight * bytes];
            sheet.CopyPixels(pixels, sheet.PixelWidth * bytes, 0);
            return new Sheet { Pixels = pixels, Width = sheet.PixelWidth, Height = sheet.PixelHeight };
        }
    }
}
