global using Avalonia;
global using Avalonia.Controls;
global using Avalonia.Controls.Documents;
global using Avalonia.Controls.Primitives;
global using Avalonia.Input;
global using Avalonia.Layout;
global using Avalonia.Media;
global using Avalonia.Threading;
global using Brush = Avalonia.Media.IBrush;
global using Cursors = Klaybou.Hands;
global using FontWeights = Avalonia.Media.FontWeight;
global using FrameworkElement = Avalonia.Controls.Control;
global using ImageSource = Avalonia.Media.IImage;
global using ResourceDictionary = Avalonia.Controls.ResourceDictionary;
global using UIElement = Avalonia.Controls.Control;

namespace System.Windows { }
namespace System.Windows.Controls { }
namespace System.Windows.Documents { }
namespace System.Windows.Input { }
namespace System.Windows.Media { }
namespace System.Windows.Threading { }

namespace Klaybou
{
    public static class Hands
    {
        public static readonly Cursor Hand = new Cursor(StandardCursorType.Hand);
    }
}
