using System.Windows;
using System.Windows.Markup;

namespace Klaybou
{
    static class ScrollStyle
    {
        const string Xaml = @"
<ResourceDictionary xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml'>
  <Style x:Key='Page' TargetType='RepeatButton'>
    <Setter Property='Focusable' Value='False'/>
    <Setter Property='Template'><Setter.Value><ControlTemplate TargetType='RepeatButton'><Border Background='Transparent'/></ControlTemplate></Setter.Value></Setter>
  </Style>
  <Style x:Key='Grip' TargetType='Thumb'>
    <Setter Property='Focusable' Value='False'/>
    <Setter Property='Template'><Setter.Value>
      <ControlTemplate TargetType='Thumb'>
        <Border Background='Transparent'>
          <Border x:Name='Bar' Background='#FFFAF9F5' Opacity='0.22' CornerRadius='2.5' Margin='{TemplateBinding Padding}'/>
        </Border>
        <ControlTemplate.Triggers>
          <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='Bar' Property='Opacity' Value='0.45'/></Trigger>
          <Trigger Property='IsDragging' Value='True'><Setter TargetName='Bar' Property='Opacity' Value='0.7'/></Trigger>
        </ControlTemplate.Triggers>
      </ControlTemplate>
    </Setter.Value></Setter>
  </Style>
  <Style TargetType='ScrollBar'>
    <Setter Property='Width' Value='13'/>
    <Setter Property='MinWidth' Value='0'/>
    <Setter Property='Template'><Setter.Value>
      <ControlTemplate TargetType='ScrollBar'>
        <Track x:Name='PART_Track' IsDirectionReversed='True'>
          <Track.DecreaseRepeatButton><RepeatButton Command='ScrollBar.PageUpCommand' Style='{StaticResource Page}'/></Track.DecreaseRepeatButton>
          <Track.Thumb><Thumb Style='{StaticResource Grip}' Padding='4,0,4,0' MinHeight='32'/></Track.Thumb>
          <Track.IncreaseRepeatButton><RepeatButton Command='ScrollBar.PageDownCommand' Style='{StaticResource Page}'/></Track.IncreaseRepeatButton>
        </Track>
      </ControlTemplate>
    </Setter.Value></Setter>
    <Style.Triggers>
      <Trigger Property='Orientation' Value='Horizontal'>
        <Setter Property='Width' Value='Auto'/>
        <Setter Property='Height' Value='13'/>
        <Setter Property='MinHeight' Value='0'/>
        <Setter Property='Template'><Setter.Value>
          <ControlTemplate TargetType='ScrollBar'>
            <Track x:Name='PART_Track'>
              <Track.DecreaseRepeatButton><RepeatButton Command='ScrollBar.PageLeftCommand' Style='{StaticResource Page}'/></Track.DecreaseRepeatButton>
              <Track.Thumb><Thumb Style='{StaticResource Grip}' Padding='0,4,0,4' MinWidth='32'/></Track.Thumb>
              <Track.IncreaseRepeatButton><RepeatButton Command='ScrollBar.PageRightCommand' Style='{StaticResource Page}'/></Track.IncreaseRepeatButton>
            </Track>
          </ControlTemplate>
        </Setter.Value></Setter>
      </Trigger>
    </Style.Triggers>
  </Style>
</ResourceDictionary>";

        public static ResourceDictionary Load() { return (ResourceDictionary)XamlReader.Parse(Settings.White ? Xaml.Replace("#FFFAF9F5", "#FF1D1B19") : Xaml); }
    }
}
